#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Category {
    Bitcoin,
    Apps,
    Security,
    Learning,
}

impl Category {
    pub const ALL: [Self; 4] = [Self::Bitcoin, Self::Apps, Self::Security, Self::Learning];

    pub fn label(self) -> &'static str {
        match self {
            Self::Bitcoin => "Bitcoin",
            Self::Apps => "Apps",
            Self::Security => "Security",
            Self::Learning => "Learning",
        }
    }
}

#[derive(Clone, Copy)]
pub enum ProjectIllustration {
    PaymentReview,
    HardwareApproval,
}

#[derive(Clone, Copy)]
pub struct Project {
    pub title: &'static str,
    pub description: &'static str,
    pub category: Category,
    pub tech_stack: &'static [&'static str],
    pub note: Option<&'static str>,
    pub illustration: Option<ProjectIllustration>,
    pub repository: Option<&'static str>,
}
