// Exercise the actual adapter and the main queue without claiming real media keys.
#import <Foundation/Foundation.h>
#import <MediaPlayer/MediaPlayer.h>
#include <assert.h>

typedef MPRemoteCommandHandlerStatus (^Handler)(MPRemoteCommandEvent *);

@interface FakeCommand : NSObject
@property(nonatomic) BOOL enabled;
@property(nonatomic, copy) Handler handler;
@end

@implementation FakeCommand
- (id)addTargetWithHandler:(Handler)handler {
    assert(!_handler);
    self.handler = handler;
    return self.handler;
}
- (void)removeTarget:(id)target {
    assert(target == self.handler);
    self.handler = nil;
}
@end

@interface FakeCenter : NSObject
@property(nonatomic, strong) FakeCommand *playCommand, *pauseCommand, *togglePlayPauseCommand;
@property(nonatomic, strong) FakeCommand *previousTrackCommand, *nextTrackCommand;
@property(nonatomic, strong) FakeCommand *changePlaybackPositionCommand, *stopCommand;
@property(nonatomic) MPNowPlayingPlaybackState playbackState;
@property(nonatomic, copy) NSDictionary *nowPlayingInfo;
@end

@implementation FakeCenter
+ (instancetype)sharedCommandCenter {
    static FakeCenter *center;
    if (!center) {
        center = [FakeCenter new];
        center.playCommand = [FakeCommand new];
        center.pauseCommand = [FakeCommand new];
        center.togglePlayPauseCommand = [FakeCommand new];
        center.previousTrackCommand = [FakeCommand new];
        center.nextTrackCommand = [FakeCommand new];
        center.changePlaybackPositionCommand = [FakeCommand new];
        center.stopCommand = [FakeCommand new];
    }
    return center;
}
+ (instancetype)defaultCenter { return self.sharedCommandCenter; }
@end

@interface FakeSeek : NSObject
@property(nonatomic) double positionTime;
@end
@implementation FakeSeek
@end

#define MPRemoteCommandCenter FakeCenter
#define MPRemoteCommand FakeCommand
#define MPNowPlayingInfoCenter FakeCenter
#define MPChangePlaybackPositionCommandEvent FakeSeek
#import "CuradoMedia.m"

static int key;
static uint64_t ticket;
static double position;
static int receive(uint64_t token, int code, double seconds) {
    key = code;
    ticket = token;
    position = seconds;
    return 1;
}

int main(void) {
    @autoreleasepool {
        FakeCenter *center = FakeCenter.defaultCenter;
        char title[] = "Música";
        curado_media_update(receive, 10, title, "Artist", 123, 1, 1, 0, 2, 0, 1);
        title[0] = 'X';
        dispatch_async(dispatch_get_main_queue(), ^{
            assert(center.playbackState == MPNowPlayingPlaybackStatePlaying);
            assert([center.nowPlayingInfo[MPMediaItemPropertyTitle] isEqual:@"Música"]);
            assert([center.nowPlayingInfo[MPNowPlayingInfoPropertyPlaybackQueueCount] intValue] == 2);
            assert(!center.previousTrackCommand.enabled && center.nextTrackCommand.enabled);
            assert(center.nextTrackCommand.handler(nil) == MPRemoteCommandHandlerStatusSuccess);
            assert(ticket == 10 && key == 4);
        });
        curado_media_update(receive, 11, "Second", "", 123, 2, 0, 1, 2, 1, 0);
        dispatch_async(dispatch_get_main_queue(), ^{
            assert(center.playbackState == MPNowPlayingPlaybackStatePaused);
            assert(center.previousTrackCommand.enabled && !center.nextTrackCommand.enabled);
            FakeSeek *seek = [FakeSeek new];
            seek.positionTime = 20.5;
            assert(center.changePlaybackPositionCommand.handler((id)seek) == MPRemoteCommandHandlerStatusSuccess);
            assert(ticket == 11 && key == 5 && position == 20.5);
        });
        curado_media_update(receive, 0, "", "", 0, 0, 0, 0, 0, 0, 0);
        dispatch_async(dispatch_get_main_queue(), ^{
            assert(!center.nowPlayingInfo && !center.playCommand.handler);
            assert(center.playbackState == MPNowPlayingPlaybackStateStopped);
        });
        curado_media_update(receive, 12, "Local", "", 5, 0, 1, 0, 0, 1, 1);
        dispatch_async(dispatch_get_main_queue(), ^{
            assert(!center.nowPlayingInfo[MPNowPlayingInfoPropertyPlaybackQueueCount]);
            assert(center.togglePlayPauseCommand.handler(nil) == MPRemoteCommandHandlerStatusSuccess);
            assert(ticket == 12 && key == 2);
            curado_media_shutdown();
        });
        curado_media_update(receive, 13, "Late", "", 5, 0, 1, 0, 0, 1, 1);
        dispatch_async(dispatch_get_main_queue(), ^{
            assert(!center.nowPlayingInfo && !center.togglePlayPauseCommand.handler);
            puts("Media adapter checks passed with simulated command and Now Playing centers.");
            exit(0);
        });
        dispatch_main();
    }
}
