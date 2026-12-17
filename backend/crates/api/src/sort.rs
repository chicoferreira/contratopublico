use serde::Deserialize;

#[derive(Debug, Deserialize, Default)]
pub struct SortBy<F> {
    pub field: F,
    pub direction: SortDirection,
}

#[derive(Debug, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub enum SortDirection {
    Ascending,
    #[default]
    Descending,
}

pub trait SortField {
    /// The attributes to sort by, in order, the ones after the first breaking ties.
    fn attributes(&self) -> &'static [&'static str];
}

impl<F: SortField> SortBy<F> {
    pub fn to_meilisearch(&self) -> Vec<String> {
        let direction = match self.direction {
            SortDirection::Ascending => "asc",
            SortDirection::Descending => "desc",
        };

        self.field
            .attributes()
            .iter()
            .map(|attribute| format!("{attribute}:{direction}"))
            .collect()
    }
}

#[derive(Debug, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub enum ContractSortField {
    Id,
    #[default]
    PublicationDate,
    SigningDate,
    Price,
}

impl ContractSortField {
    pub const SORTABLE_ATTRIBUTES: [&str; 4] = [
        "id",
        "publicationDate",
        "signingDate",
        "initialContractualPrice",
    ];
}

impl SortField for ContractSortField {
    fn attributes(&self) -> &'static [&'static str] {
        match self {
            Self::Id => &["id"],
            Self::PublicationDate => &["publicationDate", "id"],
            Self::SigningDate => &["signingDate", "id"],
            Self::Price => &["initialContractualPrice"],
        }
    }
}

#[derive(Debug, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub enum EntitySortField {
    Id,
    #[default]
    TotalAmount,
    TotalCount,
    ContractingAmount,
    ContractingCount,
    ContractedAmount,
    ContractedCount,
}

impl EntitySortField {
    pub const SORTABLE_ATTRIBUTES: [&str; 7] = [
        "id",
        "total.amount",
        "total.count",
        "contracting.amount",
        "contracting.count",
        "contracted.amount",
        "contracted.count",
    ];
}

impl SortField for EntitySortField {
    fn attributes(&self) -> &'static [&'static str] {
        match self {
            Self::Id => &["id"],
            Self::TotalAmount => &["total.amount"],
            Self::TotalCount => &["total.count"],
            Self::ContractingAmount => &["contracting.amount"],
            Self::ContractingCount => &["contracting.count"],
            Self::ContractedAmount => &["contracted.amount"],
            Self::ContractedCount => &["contracted.count"],
        }
    }
}
