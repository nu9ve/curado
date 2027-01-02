// In-process adapter for the macOS media keys and Control Center (macos-app-v1 §8).
// All MediaPlayer mutations happen on the main queue. Command handlers can run on
// other threads, and only submit a token and scalar values to the Rust worker.
#import <Foundation/Foundation.h>
#import <MediaPlayer/MediaPlayer.h>
#include <stdatomic.h>

typedef int (*Submit)(uint64_t, int, double);
static _Atomic(uint64_t) current;
static BOOL stopped;
static NSArray<MPRemoteCommand *> *commands;
static NSMutableArray *targets;

static void connectCommands(Submit submit) {
    MPRemoteCommandCenter *center = MPRemoteCommandCenter.sharedCommandCenter;
    commands = @[center.playCommand, center.pauseCommand, center.togglePlayPauseCommand,
                 center.previousTrackCommand, center.nextTrackCommand,
                 center.changePlaybackPositionCommand, center.stopCommand];
    targets = [NSMutableArray array];
    [commands enumerateObjectsUsingBlock:^(MPRemoteCommand *command, NSUInteger index, BOOL *stop) {
        id target = [command addTargetWithHandler:^MPRemoteCommandHandlerStatus(MPRemoteCommandEvent *event) {
            uint64_t token = atomic_load(&current);
            if (!token) return MPRemoteCommandHandlerStatusNoActionableNowPlayingItem;
            double seconds = 0;
            if (index == 5) {
                if (![event isKindOfClass:MPChangePlaybackPositionCommandEvent.class])
                    return MPRemoteCommandHandlerStatusCommandFailed;
                seconds = ((MPChangePlaybackPositionCommandEvent *)event).positionTime;
            }
            return submit(token, (int)index, seconds)
                ? MPRemoteCommandHandlerStatusSuccess : MPRemoteCommandHandlerStatusCommandFailed;
        }];
        [targets addObject:target];
    }];
}

static void clearSession(void) {
    atomic_store(&current, 0);
    if (!commands) return;
    [commands enumerateObjectsUsingBlock:^(MPRemoteCommand *command, NSUInteger index, BOOL *stop) {
        command.enabled = NO;
        [command removeTarget:targets[index]];
    }];
    commands = nil;
    targets = nil;
    MPNowPlayingInfoCenter *center = MPNowPlayingInfoCenter.defaultCenter;
    center.playbackState = MPNowPlayingPlaybackStateStopped;
    center.nowPlayingInfo = nil;
}

// Copy the borrowed strings before returning to Rust. A zero token releases the session.
void curado_media_update(Submit submit, uint64_t token, const char *title, const char *artist,
                         double duration, double position, double rate, uint32_t index,
                         uint32_t count, int previous, int next) {
    @autoreleasepool {
        NSString *name = [NSString stringWithUTF8String:title];
        NSString *by = [NSString stringWithUTF8String:artist];
        dispatch_async(dispatch_get_main_queue(), ^{
            if (stopped) return;
            if (!token) { clearSession(); return; }
            if (!commands) connectCommands(submit);
            atomic_store(&current, token);
            [commands enumerateObjectsUsingBlock:^(MPRemoteCommand *command, NSUInteger key, BOOL *stop) {
                command.enabled = key == 3 ? previous : key == 4 ? next : YES;
            }];
            NSMutableDictionary *info = [@{
                MPMediaItemPropertyTitle: name,
                MPMediaItemPropertyArtist: by,
                MPMediaItemPropertyPlaybackDuration: @(duration),
                MPNowPlayingInfoPropertyElapsedPlaybackTime: @(position),
                MPNowPlayingInfoPropertyPlaybackRate: @(rate),
            } mutableCopy];
            if (count) {
                info[MPNowPlayingInfoPropertyPlaybackQueueIndex] = @(index);
                info[MPNowPlayingInfoPropertyPlaybackQueueCount] = @(count);
            }
            MPNowPlayingInfoCenter *center = MPNowPlayingInfoCenter.defaultCenter;
            center.nowPlayingInfo = info;
            center.playbackState = rate == 0 ? MPNowPlayingPlaybackStatePaused : MPNowPlayingPlaybackStatePlaying;
        });
    }
}

// Tauri's Exit event runs on the main thread. Discard any pending main-queue update.
void curado_media_shutdown(void) {
    stopped = YES;
    clearSession();
}
