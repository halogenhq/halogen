//! The samples of docs/actions, which the pages include by region.

// The samples keep the reader's private items, which nothing calls.
#![allow(dead_code)]

// The samples are the reader's app code, which names the shop's modules from its crate
// root.
use app::models;

mod admin {
    pub use app::admin::*;

    // The reader's own actions, which their pages write, stand beside Shop's.
    pub mod actions {
        pub use app::admin::actions::MarkAsShipped;

        pub use crate::bulk_actions::write_bulk_action::MarkSelectedAsShipped;
        pub use crate::index::write_does::CancelOrder;
        pub use crate::modals::divide_input_steps::TakePhoneOrder;
        pub use crate::modals::give_action_input::Restock;
        pub use crate::placing_actions::run_action_no_record::CancelStaleOrders;
        pub use crate::queued_actions::limit_action::ResendConfirmation;
        pub use crate::results::hand_user_file::DownloadPackingSlip;
    }
}

pub mod bulk_actions;
pub mod index;
pub mod modals;
pub mod placing_actions;
pub mod queued_actions;
pub mod reference;
pub mod results;
