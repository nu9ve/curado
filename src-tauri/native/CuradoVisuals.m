#import <AppKit/AppKit.h>
#import <MetalKit/MetalKit.h>
#import <QuartzCore/QuartzCore.h>
#import <os/lock.h>
#include <stdatomic.h>

// Mirrors visuals::View. All positions are normalized to WKWebView bounds.
typedef struct {
    float rect[4], clip[2], camera[2];
    uint32_t scene, palette;
    float speed, glow, sensitivity;
    uint32_t visible, anchor;
} VisualView;
typedef struct {
    float rms, peak, pulse, rgb[3], style, wave[64], bins[24], conserve;
} VisualAudio;
typedef struct {
    float time, energy, aspect, peak;
    simd_float4 accent, settings, camera, bands;
} Uniforms;
_Static_assert(sizeof(VisualView) == 60 && sizeof(VisualAudio) == 384 && sizeof(Uniforms) == 80, "Visual ABI");

static os_unfair_lock mailboxLock = OS_UNFAIR_LOCK_INIT;
static VisualAudio mailbox;
static double received;
// A hidden, occluded or detached view stops asking the worker for FFTs,
// even if WebKit has suspended JS before it could report visibility.
static atomic_uint_fast64_t captureUntil;
static uint64_t nowMs(void) { return (uint64_t)(CACurrentMediaTime()*1000); }
int32_t curado_visual_requested(void) {
    return nowMs() < atomic_load_explicit(&captureUntil, memory_order_relaxed);
}

// Called only by the visual worker. A slow renderer never queues up frames.
void curado_visual_audio(const float *frame) {
    os_unfair_lock_lock(&mailboxLock);
    memcpy(&mailbox, frame, sizeof(mailbox));
    received = CACurrentMediaTime();
    os_unfair_lock_unlock(&mailboxLock);
}

@interface CuradoPipelines : NSObject {
@public
    id<MTLDevice> device;
    id<MTLCommandQueue> queue;
    id<MTLRenderPipelineState> screen, landscape, city, organism;
    id<MTLDepthStencilState> depth;
}
@end
@implementation CuradoPipelines
- (instancetype)initWithSource:(NSString *)source {
    if (!(self = [super init])) return nil;
    device = MTLCreateSystemDefaultDevice();
    queue = [device newCommandQueue];
    NSError *error = nil;
    id<MTLLibrary> library = [device newLibraryWithSource:source options:nil error:&error];
    if (!library || !queue) return nil;
    id<MTLRenderPipelineState> (^pipeline)(NSString *, NSString *) = ^(NSString *vertex, NSString *fragment) {
        MTLRenderPipelineDescriptor *spec = [MTLRenderPipelineDescriptor new];
        spec.vertexFunction = [library newFunctionWithName:vertex];
        spec.fragmentFunction = [library newFunctionWithName:fragment];
        spec.colorAttachments[0].pixelFormat = MTLPixelFormatBGRA8Unorm;
        spec.depthAttachmentPixelFormat = MTLPixelFormatDepth32Float;
        return [self->device newRenderPipelineStateWithDescriptor:spec error:NULL];
    };
    screen = pipeline(@"screen", @"scenes");
    landscape = pipeline(@"landscape", @"shade");
    city = pipeline(@"city", @"shade");
    organism = pipeline(@"organism", @"nacre");
    MTLDepthStencilDescriptor *test = [MTLDepthStencilDescriptor new];
    test.depthCompareFunction = MTLCompareFunctionLess;
    test.depthWriteEnabled = YES;
    depth = [device newDepthStencilStateWithDescriptor:test];
    return screen && landscape && city && organism && depth ? self : nil;
}
@end

static void encodeVisual(id<MTLRenderCommandEncoder> encoder, CuradoPipelines *gpu, Uniforms u, VisualAudio frame) {
    uint32_t scene = (uint32_t)u.settings.x;
    [encoder setDepthStencilState:gpu->depth];
#define BIND(data, slot) [encoder setVertexBytes:&data length:sizeof(data) atIndex:slot]; \
                         [encoder setFragmentBytes:&data length:sizeof(data) atIndex:slot]
    BIND(u,0);
    BIND(frame.wave,1);
    BIND(frame.bins,2);
#undef BIND
    [encoder setRenderPipelineState:scene == 0 ? gpu->landscape : scene == 6 ? gpu->city : gpu->screen];
    [encoder drawPrimitives:MTLPrimitiveTypeTriangle vertexStart:0 vertexCount:scene == 0 ? 96*96*6 : scene == 6 ? 12*12*36 : 3];
    if (scene == 7 || scene == 8) {
        [encoder setRenderPipelineState:gpu->organism];
        [encoder drawPrimitives:MTLPrimitiveTypeTriangle vertexStart:0 vertexCount:144*56*6];
    }
}

// Geometry in top-down points, independent of backing scale and texture size.
// Interpolate the clip as well as the drawable, including midway reversals.
typedef struct { double x,y,w,h,top,bottom; } VisualBox;
typedef struct {
    VisualBox from, target, current;
    double started, settle;
    uint32_t anchor;
    BOOL initialized, moving;
} VisualMotion;

static VisualBox fitBox(VisualBox a, CGSize viewport) {
    double scale = MIN(1.,MIN(viewport.width/MAX(1.,a.w),viewport.height/MAX(1.,a.h)));
    a.w *= scale; a.h *= scale;
    a.top *= scale; a.bottom *= scale;
    a.x = MAX(0.,MIN(a.x,viewport.width-a.w));
    a.y = MAX(-a.top,MIN(a.y,viewport.height-a.h+a.bottom));
    return a;
}

static void retarget(VisualMotion *m, VisualBox box, CGSize viewport, uint32_t anchor, double now) {
    if (!m->initialized || !anchor || !m->anchor) {
        m->current = box;
        m->moving = NO;
        m->settle = 0;
    } else if (m->anchor != anchor) {
        m->from = fitBox(m->current,viewport);
        m->started = now;
        m->moving = YES;
    } else if (!m->moving && (m->target.w != box.w || m->target.h != box.h)) {
        // Live window resize can generate many different target sizes.
        m->settle = now + .10;
    }
    m->initialized = YES;
    m->anchor = anchor;
    m->target = box;
}

static VisualBox positionAt(VisualMotion *m, double now) {
    double t = MAX(0.,(now-m->started)/.32);
    if (t>=1) m->moving = NO;
    if (!m->moving) return m->current = m->target;
    double p = t*t*(3.-2.*t);
#define MIX(field) (m->from.field + (m->target.field-m->from.field)*p)
    m->current = (VisualBox){MIX(x),MIX(y),MIX(w),MIX(h),MIX(top),MIX(bottom)};
#undef MIX
    return m->current;
}

typedef struct { CGSize pixels; NSInteger fps; } VisualQuality;
static VisualQuality qualityFor(VisualBox box, double scale, BOOL moving, BOOL conserve) {
    // One render size throughout the flight. Project with the actual frame
    // aspect so the geometry doesn't stretch as the layer changes shape.
    if (moving) return (VisualQuality){conserve ? CGSizeMake(640,400) : CGSizeMake(896,560),60};
    double area = MAX(1.,box.w*box.h);
    scale = MIN(scale,sqrt((conserve ? 640000. : 1500000.)/area));
    CGSize pixels = CGSizeMake(MAX(1.,round(box.w*scale)),MAX(1.,round(box.h*scale)));
    return (VisualQuality){pixels,area < 25000 ? 24 : (conserve ? 30 : 60)};
}

// This flipped clipping view and its drawable live for the lifetime of the main webview.
// WebKit keeps pointer handling, accessibility, focus and keyboard shortcuts.
@interface CuradoSurface : NSView <MTKViewDelegate> {
    CuradoPipelines *gpu;
    MTKView *metal;
    VisualView view;
    double last, conserveUntil;
    VisualMotion path;
    dispatch_semaphore_t capacity;
    float clockTime, motion, fade;
    simd_float2 camera;
    uint32_t scene;
    VisualAudio frame;
}
@end

@implementation CuradoSurface
- (BOOL)isFlipped { return YES; }
- (NSView *)hitTest:(NSPoint)p { return nil; }
- (instancetype)initWithGPU:(CuradoPipelines *)pipelines {
    if (!(self = [super initWithFrame:NSZeroRect])) return nil;
    gpu = pipelines;
    capacity = dispatch_semaphore_create(2);
    self.wantsLayer = YES;
    self.layer.masksToBounds = YES;
    metal = [[MTKView alloc] initWithFrame:NSZeroRect device:gpu->device];
    metal.paused = YES;
    metal.autoResizeDrawable = NO;
    metal.depthStencilPixelFormat = MTLPixelFormatDepth32Float;
    metal.delegate = self;
    [self addSubview:metal];
    fade = 1;
    scene = UINT32_MAX;
    return self;
}
- (void)layoutAt:(double)now {
    NSView *host = self.superview;
    VisualBox b = positionAt(&path,now);
    CGFloat visible = MAX(1,b.h-b.top-b.bottom);
    NSRect bounds = host.bounds;
    CGFloat y = host.isFlipped ? b.y+b.top : bounds.size.height-b.y-b.h+b.bottom;
    NSRect next = NSMakeRect(bounds.origin.x+b.x,bounds.origin.y+y,b.w,visible);
    NSRect child = NSMakeRect(0,-b.top,b.w,b.h);
    if (!NSEqualRects(self.frame,next)) self.frame = next;
    if (!NSEqualRects(metal.frame,child)) metal.frame = child;
    CGFloat radius = b.top > 0 || b.bottom > 0 ? 0 : MIN(12.,b.h*.16);
    if (self.layer.cornerRadius != radius) self.layer.cornerRadius = radius;
    VisualQuality quality = qualityFor(b,host.window.backingScaleFactor ?: 1,
                                       path.moving || now<path.settle,now<conserveUntil);
    if (!CGSizeEqualToSize(quality.pixels,metal.drawableSize)) metal.drawableSize = quality.pixels;
    if (metal.preferredFramesPerSecond != quality.fps) metal.preferredFramesPerSecond = quality.fps;
}
- (void)apply:(VisualView)v {
    CGSize bounds = self.superview.bounds.size;
    CGFloat w=bounds.width,h=bounds.height;
    VisualBox box = {v.rect[0]*w,v.rect[1]*h,v.rect[2]*w,v.rect[3]*h,v.clip[0]*h,v.clip[1]*h};
    if (!v.visible || box.w < 1 || box.h-box.top-box.bottom < 1) {
        atomic_store_explicit(&captureUntil,0,memory_order_relaxed);
        metal.paused = YES;
        self.hidden = YES;
        last = 0;
        path.initialized = NO;
        return;
    }
    view = v;
    if (scene == UINT32_MAX || !v.anchor) { scene = v.scene; fade = 1; }
    double now = CACurrentMediaTime();
    retarget(&path,box,bounds,v.anchor,now);
    [self layoutAt:now];
    if (self.hidden) self.hidden = NO;
    if (metal.paused) metal.paused = NO;
}

- (void)mtkView:(MTKView *)v drawableSizeWillChange:(CGSize)size {}
- (void)drawInMTKView:(MTKView *)v {
    if (self.hidden || !(self.window.occlusionState & NSWindowOcclusionStateVisible)) return;
    double now = CACurrentMediaTime();
    atomic_store_explicit(&captureUntil,nowMs()+350,memory_order_relaxed);
    float dt = last ? fmin(now-last,.08) : 1.f/30;
    last = now;
    VisualAudio target;
    os_unfair_lock_lock(&mailboxLock);
    target = mailbox;
    BOOL hasFrame = received > 0;
    double age = now-received;
    os_unfair_lock_unlock(&mailboxLock);
    if (age > .35) {
        memset(target.bins,0,sizeof(target.bins));
        memset(target.wave,0,sizeof(target.wave));
        target.rms = target.peak = target.pulse = 0;
    }
    // Back off quickly, recover slowly across repeated pitch changes.
    if ((age < .35 && target.conserve) || dt > .06) conserveUntil = now + 2.;
    [self layoutAt:now];
    float k = 1-expf(-dt*16);
    for (int i=0;i<24;i++) frame.bins[i] += (target.bins[i]-frame.bins[i])*k;
    for (int i=0;i<64;i++) frame.wave[i] += (target.wave[i]-frame.wave[i])*k;
    frame.pulse += (target.pulse-frame.pulse)*(target.pulse>frame.pulse ? .8 : k);
    frame.rms += (target.rms-frame.rms)*k;
    camera += ((simd_float2){view.camera[0],view.camera[1]}-camera)*k;
    simd_float4 bands = {0,0,0,0};
    for (int i=0;i<24;i++) {
        int b = i < 7 ? 0 : (i < 17 ? 1 : 2);
        bands[b] = fmaxf(bands[b],frame.bins[i]*view.sensitivity);
    }
    float beat = fminf(1.4,frame.pulse*view.sensitivity);
    motion += (1+.32*bands.x+.8*beat-motion)*k;
    clockTime += dt*view.speed*motion;
    if (view.scene != scene) {
        fade = fmaxf(0,fade-dt*7);
        if (fade == 0) scene = view.scene;
    } else fade = fminf(1,fade+dt*5);
    if (metal.layer.opacity != fade) metal.layer.opacity = fade;
    simd_float4 accent = {target.rgb[0],target.rgb[1],target.rgb[2],1};
    if (!hasFrame) accent = (simd_float4){.84,.38,.33,1};
    if (view.palette == 1) accent = (simd_float4){accent.z,.48+.44*accent.x,.96,1};
    if (view.palette == 2) accent = (simd_float4){.98,.36+.48*accent.y,.12,1};
    if (view.palette == 3) accent = (simd_float4){.52+.42*accent.x,.28,.93,1};
    Uniforms u = { clockTime,frame.rms,path.current.w/MAX(1,path.current.h),target.peak,
        accent,{scene,view.glow,view.sensitivity,view.palette*1.57f},
        {camera.x,camera.y,target.style,beat},bands };
    // Drop a visual submission instead of queuing work behind a late GPU.
    dispatch_semaphore_t slots = capacity;
    if (dispatch_semaphore_wait(slots,DISPATCH_TIME_NOW)) {
        conserveUntil = now + 2.;
        return;
    }
    MTLRenderPassDescriptor *pass = v.currentRenderPassDescriptor;
    id<CAMetalDrawable> drawable = v.currentDrawable;
    id<MTLCommandBuffer> buffer = pass && drawable ? [gpu->queue commandBuffer] : nil;
    id<MTLRenderCommandEncoder> encoder = [buffer renderCommandEncoderWithDescriptor:pass];
    if (!encoder) { dispatch_semaphore_signal(slots); return; }
    [buffer addCompletedHandler:^(id<MTLCommandBuffer> completed) {
        dispatch_semaphore_signal(slots);
    }];
    encodeVisual(encoder, gpu, u, frame);
    [encoder endEncoding];
    [buffer presentDrawable:drawable];
    [buffer commit];
}
@end

// Main-thread only. -1 unavailable, 0 preparing, 1 ready. The canvas stays
// usable while Metal compiles off the main thread or if the device is absent.
int32_t curado_visual_view(void *webview, const VisualView *view, const uint8_t *bytes, size_t length) {
    static __weak CuradoSurface *surface;
    static CuradoPipelines *gpu;
    static int32_t status;
    static BOOL started;
    NSView *host = (__bridge NSView *)webview;
    if (!host || !NSThread.isMainThread) return -1;
    if (!view->visible) {
        [surface apply:*view];
        return status;
    }
    if (!started) {
        started = YES;
        NSString *source = [[NSString alloc] initWithBytes:bytes length:length encoding:NSUTF8StringEncoding];
        dispatch_async(dispatch_get_global_queue(QOS_CLASS_USER_INITIATED,0), ^{
            CuradoPipelines *ready = [[CuradoPipelines alloc] initWithSource:source];
            dispatch_async(dispatch_get_main_queue(), ^{
                gpu = ready;
                status = ready ? 1 : -1;
            });
        });
    }
    if (!gpu) return status;
    if (surface.superview != host) {
        [surface removeFromSuperview];
        CuradoSurface *panel = [[CuradoSurface alloc] initWithGPU:gpu];
        [host addSubview:panel positioned:NSWindowAbove relativeTo:nil];
        surface = panel;
    }
    [surface apply:*view];
    return 1;
}
