//! The macOS adapter of nu9ve-notifications-v1 §8: `UNUserNotificationCenter`, published by the app
//! itself. It needs a real bundle, so `tauri dev` and tests get [`notify::Unavailable`] instead of the
//! exception the framework raises without one.
use crate::notify::{self, Adapter, Fault, Permission, Plan};
use block2::RcBlock;
use objc2::rc::Retained;
use objc2::runtime::{Bool, NSObject, NSObjectProtocol, ProtocolObject};
use objc2::{define_class, msg_send, AllocAnyThread};
use objc2_foundation::{NSBundle, NSError, NSString};
use objc2_user_notifications::{
    UNAuthorizationOptions, UNAuthorizationStatus, UNMutableNotificationContent, UNNotification,
    UNNotificationPresentationOptions, UNNotificationRequest, UNNotificationResponse,
    UNNotificationSettings, UNNotificationSound, UNUserNotificationCenter,
    UNUserNotificationCenterDelegate,
};
use std::ptr::NonNull;
use std::sync::mpsc;
use std::sync::{Arc, OnceLock};
use std::time::Duration;

/// Called with the progress id of a clicked notification, or `None` when it named nothing valid.
pub type Opened = Box<dyn Fn(Option<String>) + Send + Sync>;
static OPENED: OnceLock<Opened> = OnceLock::new();
/// How long the person may take to answer the permission dialog before Settings reads the state again.
const ASKING: Duration = Duration::from_secs(120);
const READING: Duration = Duration::from_secs(5);
/// `UNErrorCodeNotificationsNotAllowed`.
const NOT_ALLOWED: isize = 1;

define_class!(
    #[unsafe(super(NSObject))]
    #[name = "CuradoNotificationDelegate"]
    struct Delegate;

    unsafe impl NSObjectProtocol for Delegate {}

    unsafe impl UNUserNotificationCenterDelegate for Delegate {
        /// A copy that arrives while curado is in front is still shown: it was queued while it was not.
        #[unsafe(method(userNotificationCenter:willPresentNotification:withCompletionHandler:))]
        fn will_present(
            &self,
            _center: &UNUserNotificationCenter,
            _notification: &UNNotification,
            handler: &block2::DynBlock<dyn Fn(UNNotificationPresentationOptions)>,
        ) {
            handler.call((UNNotificationPresentationOptions::Banner
                | UNNotificationPresentationOptions::List
                | UNNotificationPresentationOptions::Sound,));
        }

        /// The click: the identifier is validated before anything navigates (§4).
        #[unsafe(method(userNotificationCenter:didReceiveNotificationResponse:withCompletionHandler:))]
        fn did_receive(
            &self,
            _center: &UNUserNotificationCenter,
            response: &UNNotificationResponse,
            handler: &block2::DynBlock<dyn Fn()>,
        ) {
            let id = response.notification().request().identifier().to_string();
            if let Some(opened) = OPENED.get() {
                opened(notify::activation(&id).map(str::to_owned));
            }
            handler.call(());
        }
    }
);
impl Delegate {
    fn new() -> Retained<Self> {
        let this = Self::alloc().set_ivars(());
        unsafe { msg_send![super(this), init] }
    }
}

/// Whether this process runs from an app bundle with an identifier, which the framework requires.
fn bundled() -> bool {
    let bundle = NSBundle::mainBundle();
    bundle.bundleIdentifier().is_some() && bundle.bundlePath().to_string().ends_with(".app")
}
/// The adapter for this process, with the click delegate installed. Call it once, at startup.
pub fn install(opened: Opened) -> Arc<dyn Adapter> {
    if !bundled() {
        return Arc::new(notify::Unavailable);
    }
    let _ = OPENED.set(opened);
    let delegate = Delegate::new();
    UNUserNotificationCenter::currentNotificationCenter()
        .setDelegate(Some(ProtocolObject::from_ref(&*delegate)));
    // The center holds its delegate weakly: this one lives as long as the app.
    std::mem::forget(delegate);
    Arc::new(MacOs)
}

struct MacOs;
impl Adapter for MacOs {
    fn permission(&self) -> Permission {
        let (tx, rx) = mpsc::channel();
        let block = RcBlock::new(move |settings: NonNull<UNNotificationSettings>| {
            let status = unsafe { settings.as_ref() }.authorizationStatus();
            let _ = tx.send(status);
        });
        UNUserNotificationCenter::currentNotificationCenter()
            .getNotificationSettingsWithCompletionHandler(&block);
        match rx.recv_timeout(READING) {
            Ok(UNAuthorizationStatus::NotDetermined) => Permission::NotDetermined,
            Ok(UNAuthorizationStatus::Denied) => Permission::Denied,
            Ok(_) => Permission::Granted,
            Err(_) => Permission::Unavailable,
        }
    }
    fn request(&self) -> Permission {
        let (tx, rx) = mpsc::channel();
        let block = RcBlock::new(move |_granted: Bool, _error: *mut NSError| {
            let _ = tx.send(());
        });
        UNUserNotificationCenter::currentNotificationCenter()
            .requestAuthorizationWithOptions_completionHandler(
                UNAuthorizationOptions::Alert | UNAuthorizationOptions::Sound,
                &block,
            );
        let _ = rx.recv_timeout(ASKING);
        self.permission()
    }
    fn deliver(&self, plan: &Plan) -> Result<(), Fault> {
        plan.check()?;
        let content = UNMutableNotificationContent::new();
        content.setTitle(&NSString::from_str(&plan.title));
        content.setBody(&NSString::from_str(&plan.body));
        if plan.sound {
            content.setSound(Some(&UNNotificationSound::defaultSound()));
        }
        let request = UNNotificationRequest::requestWithIdentifier_content_trigger(
            &NSString::from_str(&plan.id),
            &content,
            None,
        );
        let (tx, rx) = mpsc::channel();
        let block = RcBlock::new(move |error: *mut NSError| {
            let code = unsafe { error.as_ref() }.map(|error| error.code());
            let _ = tx.send(code);
        });
        UNUserNotificationCenter::currentNotificationCenter()
            .addNotificationRequest_withCompletionHandler(&request, Some(&block));
        match rx.recv_timeout(notify::DEADLINE) {
            Ok(None) => Ok(()),
            Ok(Some(NOT_ALLOWED)) => Err(Fault::permanent("notifications_disabled")),
            Ok(Some(_)) => Err(Fault::retryable("system_error")),
            Err(_) => Err(Fault::retryable("adapter_timeout")),
        }
    }
}
