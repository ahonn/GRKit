//! The system share sheet: `UIActivityViewController` with the link of a
//! share. Its item source gives the title and the cover as the preview
//! (`LPLinkMetadata`), so the sheet shows them without a fetch of the page.

use dispatch2::DispatchQueue;
use futures_channel::oneshot;
use objc2::rc::Retained;
use objc2::runtime::AnyObject;
use objc2::{AnyThread, DefinedClass, MainThreadMarker, MainThreadOnly, define_class, msg_send};
use objc2_foundation::{
    NSArray, NSData, NSItemProvider, NSObject, NSObjectProtocol, NSString, NSURL,
};
use objc2_link_presentation::LPLinkMetadata;
use objc2_ui_kit::{UIActivityItemSource, UIActivityType, UIActivityViewController, UIImage};

use super::name_prompt::top_controller;
use crate::platform::ShareSheet;

pub(super) struct ShareIvars {
    url: Retained<NSURL>,
    title: Retained<NSString>,
    icon: Option<Retained<UIImage>>,
}

define_class!(
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[ivars = ShareIvars]
    pub(super) struct ShareItem;

    unsafe impl NSObjectProtocol for ShareItem {}

    unsafe impl UIActivityItemSource for ShareItem {
        #[unsafe(method_id(activityViewControllerPlaceholderItem:))]
        fn placeholder(&self, _controller: &UIActivityViewController) -> Retained<AnyObject> {
            self.link()
        }

        #[unsafe(method_id(activityViewController:itemForActivityType:))]
        fn item(
            &self,
            _controller: &UIActivityViewController,
            _activity: Option<&UIActivityType>,
        ) -> Option<Retained<AnyObject>> {
            Some(self.link())
        }

        #[unsafe(method_id(activityViewController:subjectForActivityType:))]
        fn subject(
            &self,
            _controller: &UIActivityViewController,
            _activity: Option<&UIActivityType>,
        ) -> Retained<NSString> {
            self.ivars().title.clone()
        }
    }

    impl ShareItem {
        /// The preview of the sheet (`UIActivityItemSource`, iOS 13).
        #[unsafe(method_id(activityViewControllerLinkMetadata:))]
        fn link_metadata(&self, _controller: &UIActivityViewController) -> Option<Retained<LPLinkMetadata>> {
            let ivars = self.ivars();
            // SAFETY: a new metadata object, set on the main thread before UIKit reads it.
            unsafe {
                let metadata = LPLinkMetadata::new();
                metadata.setOriginalURL(Some(&ivars.url));
                metadata.setURL(Some(&ivars.url));
                metadata.setTitle(Some(&ivars.title));
                if let Some(icon) = &ivars.icon {
                    let provider = NSItemProvider::initWithObject(
                        NSItemProvider::alloc(),
                        objc2::runtime::ProtocolObject::from_ref(&**icon),
                    );
                    metadata.setIconProvider(Some(&provider));
                }
                Some(metadata)
            }
        }
    }
);

impl ShareItem {
    fn link(&self) -> Retained<AnyObject> {
        Retained::into_super(Retained::into_super(self.ivars().url.clone()))
    }
}

/// Opens the share sheet; false when there is no screen to open it on.
pub async fn share(sheet: ShareSheet) -> bool {
    let (reply, answer) = oneshot::channel();
    DispatchQueue::main().exec_async(move || {
        let _ = reply.send(present(sheet));
    });
    answer.await.unwrap_or(false)
}

fn present(sheet: ShareSheet) -> bool {
    let Some(mtm) = MainThreadMarker::new() else {
        return false;
    };
    let Some(top) = top_controller(mtm) else {
        return false;
    };
    let Some(url) = NSURL::URLWithString(&NSString::from_str(&sheet.url)) else {
        return false;
    };
    let icon = sheet
        .image
        .as_deref()
        .and_then(|png| UIImage::imageWithData(&NSData::with_bytes(png)));
    let item = ShareItem::alloc(mtm).set_ivars(ShareIvars {
        url,
        title: NSString::from_str(&sheet.title),
        icon,
    });
    // SAFETY: NSObject's `init` on a new instance of a subclass with its ivars set.
    let item: Retained<ShareItem> = unsafe { msg_send![super(item), init] };
    let items = NSArray::from_retained_slice(&[Retained::into_super(Retained::into_super(item))]);
    // SAFETY: the items are an item source, as UIKit expects.
    let controller = unsafe {
        UIActivityViewController::initWithActivityItems_applicationActivities(
            UIActivityViewController::alloc(mtm),
            &items,
            None,
        )
    };
    // On iPad the sheet is a popover, which needs an anchor.
    if let Some(popover) = controller.popoverPresentationController() {
        popover.setSourceView(top.view().as_deref());
    }
    top.presentViewController_animated_completion(&controller, true, None);
    true
}
