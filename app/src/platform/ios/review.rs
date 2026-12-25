//! The App Store's rating dialog. Its successor, `AppStore.requestReview`, is
//! Swift only, so this asks through `SKStoreReviewController`.
#![allow(deprecated)]

use dispatch2::DispatchQueue;
use objc2::{ClassType, MainThreadMarker, msg_send};
use objc2_store_kit::SKStoreReviewController;

use super::name_prompt::top_controller;

/// Asks StoreKit for the dialog; it may show nothing.
pub async fn request() {
    DispatchQueue::main().exec_async(|| {
        let Some(scene) = MainThreadMarker::new()
            .and_then(top_controller)
            .and_then(|top| top.view())
            .and_then(|view| view.window())
            .and_then(|window| window.windowScene())
        else {
            return;
        };
        // SAFETY: a class method of StoreKit (iOS 14), on the main thread
        // with a live window scene. The binding leaves it out.
        unsafe {
            let _: () = msg_send![SKStoreReviewController::class(), requestReviewInScene: &*scene];
        }
    });
}
