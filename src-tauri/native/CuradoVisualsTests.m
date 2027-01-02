// Headless pipeline contract. No NSApplication, view, audio device or image files.
#import "CuradoVisuals.m"
#include <assert.h>
#include <fcntl.h>
#include <unistd.h>
#include <errno.h>

static uint64_t fingerprint(CuradoPipelines *gpu, int scene, float level, int style, int w, int h) {
    MTLTextureDescriptor *spec = [MTLTextureDescriptor texture2DDescriptorWithPixelFormat:MTLPixelFormatBGRA8Unorm width:w height:h mipmapped:NO];
    spec.usage = MTLTextureUsageRenderTarget;
    spec.storageMode = MTLStorageModeShared;
    id<MTLTexture> color = [gpu->device newTextureWithDescriptor:spec];
    spec.pixelFormat = MTLPixelFormatDepth32Float;
    spec.storageMode = MTLStorageModePrivate;
    MTLRenderPassDescriptor *pass = [MTLRenderPassDescriptor new];
    pass.colorAttachments[0].texture = color;
    pass.colorAttachments[0].loadAction = MTLLoadActionClear;
    pass.colorAttachments[0].storeAction = MTLStoreActionStore;
    pass.depthAttachment.texture = [gpu->device newTextureWithDescriptor:spec];
    pass.depthAttachment.loadAction = MTLLoadActionClear;
    pass.depthAttachment.clearDepth = 1;
    id<MTLCommandBuffer> command = [gpu->queue commandBuffer];
    id<MTLRenderCommandEncoder> encoder = [command renderCommandEncoderWithDescriptor:pass];
    VisualAudio audio = {0};
    for(int i=0;i<64;i++) audio.wave[i] = level*sinf(i*.2);
    for(int i=0;i<24;i++) audio.bins[i] = level*(i+1)/24.f;
    Uniforms u = {2.7,level/3,w/(float)h,level,{.84,.38,.33,1},{scene,1,1,0},
        {0,0,style,level},{level,level*.65f,level*.4f,0}};
    encodeVisual(encoder,gpu,u,audio);
    [encoder endEncoding];
    [command commit];
    [command waitUntilCompleted];
    assert(command.status == MTLCommandBufferStatusCompleted);
    uint32_t pixels[w*h];
    [color getBytes:pixels bytesPerRow:w*4 fromRegion:MTLRegionMake2D(0,0,w,h) mipmapLevel:0];
    uint64_t result = 0;
    int varied = 0;
    for(int i=0;i<w*h;i++) {
        varied += pixels[i]!=pixels[0];
        result = result*31 + pixels[i];
    }
    assert(varied>0);
    return result;
}
static const VisualBox anchors[] = {
    {680,80,690,420,0,0}, {16,39,78,70,0,0},
    {1100,12,76,32,0,0}, {245,60,1150,770,0,0}
};
static void motionChecks(void) {
    VisualMotion m = {0};
    CGSize full = CGSizeMake(1440,940), mini = CGSizeMake(380,132);
    retarget(&m,anchors[0],full,1,0);
    assert(!m.moving);
    retarget(&m,anchors[3],full,3,0);
    VisualBox halfway = positionAt(&m,.16);
    assert(halfway.w == (anchors[0].w+anchors[3].w)*.5);
    retarget(&m,anchors[2],full,4,.16);
    assert(positionAt(&m,.16).w == halfway.w);
    retarget(&m,anchors[1],mini,2,.20);
    CGSize previous = CGSizeZero;
    int changes = 0;
    for (int i=0;i<=60;i++) {
        double now = .20+i/120.;
        VisualBox b = positionAt(&m,now);
        assert(b.x>=0 && b.y>=0 && b.x+b.w<=mini.width+.001 && b.y+b.h<=mini.height+.001);
        VisualQuality q = qualityFor(b,2,m.moving,YES);
        assert(q.fps == (m.moving ? 60 : 24));
        changes += !CGSizeEqualToSize(q.pixels,previous);
        previous = q.pixels;
    }
    assert(changes==2 && m.current.w==78 && !m.moving);
    retarget(&m,anchors[3],full,0,1);
    assert(!m.moving && positionAt(&m,1).w==1150);
    VisualQuality normal = qualityFor(m.current,2,NO,NO), low = qualityFor(m.current,2,NO,YES);
    assert(low.fps==30 && normal.fps==60 && low.pixels.width < normal.pixels.width);
    retarget(&m,(VisualBox){100,-85,480,320,100,0},full,1,2);
    retarget(&m,anchors[2],full,4,2.1);
    VisualBox clipped = positionAt(&m,2.26);
    assert(fabs(clipped.top-50)<.0001 && clipped.top+clipped.y>=0);
    atomic_store(&captureUntil,nowMs()+350);
    assert(curado_visual_requested());
    atomic_store(&captureUntil,0);
    assert(!curado_visual_requested());
    puts("motion, interruptions, clipping, reduced motion, workload and capture checks passed");
}

// Repeat layout changes on the actual GPU without creating a view. Reuse the
// attachments for each flight. Only this test waits for GPU completion.
// --feed accepts a single local writer of VisualAudio packets. A stale
// producer must never hold up rendering or keep this test process alive.
static void loadProbe(CuradoPipelines *gpu, BOOL feed) {
    int updates=0, active=0;
    if (feed) {
        int flags=fcntl(STDIN_FILENO,F_GETFL);
        assert(flags>=0 && fcntl(STDIN_FILENO,F_SETFL,flags|O_NONBLOCK)==0);
    }
    MTLRenderPassDescriptor *pass = [MTLRenderPassDescriptor new];
    pass.colorAttachments[0].loadAction = MTLLoadActionClear;
    pass.colorAttachments[0].storeAction = MTLStoreActionStore;
    pass.depthAttachment.loadAction = MTLLoadActionClear;
    pass.depthAttachment.clearDepth = 1;
    VisualMotion m = {0};
    VisualAudio audio = {0};
    for(int i=0;i<24;i++) audio.bins[i]=.6;
    for(int i=0;i<64;i++) audio.wave[i]=sinf(i*.3);
    int previous=-1, resizes=0, frames=0, late=0;
    double peak=0, total=0;
    CGSize size=CGSizeZero;
    double start=CACurrentMediaTime();
    puts("GPU load ready");
    fflush(stdout);
    BOOL ended=NO;
    while (!ended && CACurrentMediaTime()-start<(feed?130.:18.)) {
        if (feed) {
            for (int i=0;i<32;i++) {
                VisualAudio next;
                ssize_t n=read(STDIN_FILENO,&next,sizeof(next));
                if (n==0) {ended=YES; break;}
                if (n<0 && (errno==EAGAIN || errno==EINTR)) break;
                assert(n==sizeof(next));
                audio=next;
                updates++;
                active+=audio.peak>0 && audio.rms>0;
            }
        }
        @autoreleasepool {
            double begin=CACurrentMediaTime(), elapsed=begin-start;
            int index=(int)(elapsed/.60)%4;
            if (previous!=index) {
                CGSize viewport=index==1?CGSizeMake(460,132):CGSizeMake(1440,940);
                retarget(&m,anchors[index],viewport,index+1,begin);
                previous=index;
            }
            VisualBox b=positionAt(&m,begin);
            VisualQuality q=qualityFor(b,2,m.moving,YES);
            if (!CGSizeEqualToSize(size,q.pixels)) {
                size=q.pixels;
                resizes++;
                MTLTextureDescriptor *spec=[MTLTextureDescriptor texture2DDescriptorWithPixelFormat:MTLPixelFormatBGRA8Unorm width:size.width height:size.height mipmapped:NO];
                spec.usage=MTLTextureUsageRenderTarget;
                spec.storageMode=MTLStorageModePrivate;
                pass.colorAttachments[0].texture=[gpu->device newTextureWithDescriptor:spec];
                spec.pixelFormat=MTLPixelFormatDepth32Float;
                pass.depthAttachment.texture=[gpu->device newTextureWithDescriptor:spec];
            }
            Uniforms u={elapsed,.26,b.w/b.h,.8,{.84,.38,.33,1},{(int)(elapsed/.73)%10,1,1,0},
                        {0,0,2,.5+.5*sinf(12*elapsed)},{.6,.4,.3,0}};
            if (feed) {
                u.energy=audio.rms;
                u.peak=audio.peak;
                u.camera.w=audio.pulse;
                u.bands=(simd_float4){0,0,0,0};
                for(int i=0;i<24;i++){
                    int k=i<7?0:(i<17?1:2);
                    u.bands[k]=fmaxf(u.bands[k],audio.bins[i]);
                }
            }
            id<MTLCommandBuffer> cmd=[gpu->queue commandBuffer];
            id<MTLRenderCommandEncoder> enc=[cmd renderCommandEncoderWithDescriptor:pass];
            encodeVisual(enc,gpu,u,audio);
            [enc endEncoding];
            [cmd commit];
            [cmd waitUntilCompleted];
            assert(cmd.status==MTLCommandBufferStatusCompleted);
            double gpuMs=(cmd.GPUEndTime-cmd.GPUStartTime)*1000;
            peak=fmax(peak,gpuMs);
            total+=gpuMs;
            frames++;
            double slack=1./q.fps-(CACurrentMediaTime()-begin);
            if (slack>0) [NSThread sleepForTimeInterval:slack]; else late++;
        }
    }
    if (feed) {
        assert(ended && active>0 && frames>0);
        printf("{\"kind\":\"offscreen Metal\",\"updates\":%d,\"active\":%d,\"frames\":%d,\"texturePairs\":%d,\"meanGpuMs\":%.3f,\"maxGpuMs\":%.3f,\"lateSubmissions\":%d}\n",updates,active,frames,resizes,total/frames,peak,late);
        return;
    }
    printf("frames=%d texturePairs=%d meanGpuMs=%.3f maxGpuMs=%.3f lateSubmissions=%d\n",frames,resizes,total/frames,peak,late);
}

int main(int argc, char **argv) {
    @autoreleasepool {
        NSString *source = [NSString stringWithContentsOfFile:@"src-tauri/native/CuradoVisuals.metal" encoding:NSUTF8StringEncoding error:NULL];
        CuradoPipelines *gpu = [[CuradoPipelines alloc] initWithSource:source];
        if (!gpu) { fprintf(stderr,"Metal device or pipeline unavailable\n"); return 1; }
        motionChecks();
        if (argc==2 && strcmp(argv[1],"--load")==0) {loadProbe(gpu,NO);return 0;}
        if (argc==2 && strcmp(argv[1],"--feed")==0) {loadProbe(gpu,YES);return 0;}
        uint64_t hashes[10];
        for(int scene=0;scene<10;scene++) {
            @autoreleasepool {
                hashes[scene] = fingerprint(gpu,scene,0,0,192,108);
                for(int i=0;i<scene;i++) assert(hashes[scene]!=hashes[i]);
                assert(hashes[scene]!=fingerprint(gpu,scene,.8,0,192,108));
                uint64_t compact = fingerprint(gpu,scene,.6,0,78,70);
                for(int style=1;style<=4;style++) assert(compact!=fingerprint(gpu,scene,.6,style,78,70));
            }
            printf("scene %d passed\n",scene);
        }
    }
    return 0;
}
