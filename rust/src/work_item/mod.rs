//! The work item of each pane's branch, like `feature/1234-login`: a badge with its state, sprint and parent that moves it
//! to its next state. Also the item tab with its description, comments and linked pull requests, the Sprint block of a
//! Project page, and the Work items section under each project, the work items assigned to you in the current sprint.
//!
//! The main script (`main_frame.rs`, started by the crate's main) sets the badges and the Work items sections. The item
//! tab (`--features item`, `item_page.rs`) and the Sprint block (`--features sprint`, `sprint_page.rs`) run `az`
//! themselves.

mod az;
mod branch;
mod html;
mod item;
#[cfg(feature = "item")]
mod item_page;
#[cfg(feature = "main")]
pub mod main_frame;
mod parts;
#[cfg(feature = "main")]
mod project_sections;
mod sections;
#[cfg(feature = "sprint")]
mod sprint_page;
mod type_color;
mod urls;
mod view;
