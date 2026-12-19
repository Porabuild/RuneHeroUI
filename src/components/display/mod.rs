//! Display components — surfaces, cards, typography, rules, loaders, scroll
//! shadows, embedded Lucide icons, status alerts, and avatars.

mod alert;
mod avatar;
mod card;
mod hero_icon;
mod scroll_shadow;
mod separator;
mod skeleton;
mod spinner;
mod surface;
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
pub use scroll_shadow::{ScrollShadow, ScrollShadowVisibility};
pub use separator::{Separator, SeparatorVariant};
pub use skeleton::Skeleton;
pub use spinner::{Spinner, SpinnerSize};
pub use surface::{Surface, SurfaceVariant};
pub use typography::{
    Code, Heading, HeadingLevel, Text, TextAlign, TextColor, TextSize, TextWeight,
};
