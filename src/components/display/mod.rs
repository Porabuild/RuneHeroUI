//! Display components — surfaces, cards, typography, rules, loaders, scroll
//! shadows, embedded Lucide icons, status alerts, avatars, progress circles,
//! and data tables.

mod alert;
mod avatar;
mod card;
mod hero_icon;
mod progress_circle;
mod scroll_shadow;
mod separator;
mod skeleton;
mod spinner;
mod surface;
mod table;
mod typography;

#[cfg(test)]
mod tests;

pub use alert::{Alert, AlertStatus};
pub use avatar::{
    Avatar, AvatarGroup, AvatarGroupCount, AvatarGroupOverlap, AvatarSize, AvatarVariant,
};
pub use card::{
    Card, CardContent, CardDescription, CardFooter, CardHeader, CardTitle, CardVariant,
};
pub use hero_icon::{HeroIcon, HeroIconSize};
pub use progress_circle::ProgressCircle;
pub use scroll_shadow::{ScrollShadow, ScrollShadowVisibility};
pub use separator::{Separator, SeparatorVariant};
pub use skeleton::Skeleton;
pub use spinner::{Spinner, SpinnerSize};
pub use surface::{Surface, SurfaceVariant};
pub use table::{
    Table, TableAlign, TableCell, TableColumn, TableRow, TableSort, TableSortDirection,
    TableVariant,
};
pub use typography::{
    Code, Heading, HeadingLevel, Text, TextAlign, TextColor, TextSize, TextWeight,
};
