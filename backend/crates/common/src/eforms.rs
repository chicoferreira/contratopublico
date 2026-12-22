//! Codelists from [eForms](https://github.com/OP-TED/eForms-SDK/tree/develop/codelists).

use serde::{Deserialize, Serialize};

macro_rules! codelist {
    ($(#[$meta:meta])* $name:ident($type_name:literal) { $($variant:ident => $label:literal,)* }) => {
        $(#[$meta])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, sqlx::Type)]
        #[serde(rename_all = "kebab-case")]
        #[sqlx(type_name = $type_name, rename_all = "kebab-case")]
        pub enum $name {
            $($variant),*
        }

        impl $name {
            pub const ALL: &[Self] = &[$(Self::$variant),*];

            pub fn label(self) -> &'static str {
                match self {
                    $(Self::$variant => $label),*
                }
            }

            pub fn from_label(label: &str) -> Option<Self> {
                let label = label.to_lowercase();
                Self::ALL
                    .iter()
                    .copied()
                    .find(|value| value.label().to_lowercase() == label)
            }
        }
    };
}

codelist! {
    /// From the [`buyer-legal-type`](https://github.com/OP-TED/eForms-SDK/blob/develop/codelists/buyer-legal-type.gc) codelist.
    EntityType("entity_type") {
        BodyPl => "Organismo de direito público",
        BodyPlCga => "Organismo de direito público, controlado por uma autoridade da administração central",
        BodyPlLa => "Organismo de direito público, controlado por uma autoridade local",
        BodyPlRa => "Organismo de direito público, controlado por uma autoridade regional",
        Cga => "Autoridade da administração central",
        DefCont => "Contratante do domínio da defesa",
        EuInsBodAg => "Instituição, órgão ou agência da UE",
        IntOrg => "Organização internacional",
        La => "Autoridade local",
        OrgSub => "Organização que adjudica um contrato subvencionado por uma autoridade adjudicante",
        OrgSubCga => "Organização que adjudica um contrato subvencionado por uma autoridade da administração central",
        OrgSubLa => "Organização que adjudica um contrato subvencionado por uma autoridade local",
        OrgSubRa => "Organização que adjudica um contrato subvencionado por uma autoridade regional",
        PubUndert => "Empresa pública",
        PubUndertCga => "Empresa pública, controlada por uma autoridade da administração central",
        PubUndertLa => "Empresa pública, controlada por uma autoridade local",
        PubUndertRa => "Empresa pública, controlada por uma autoridade regional",
        Ra => "Autoridade regional",
        SpecRightsEntity => "Entidade com direitos especiais ou exclusivos",
    }
}

codelist! {
    /// From the [`main-activity`](https://github.com/OP-TED/eForms-SDK/blob/develop/codelists/main-activity.gc) codelist.
    EntityActivity("entity_activity") {
        Airport => "Atividades aeroportuárias",
        Defence => "Defesa",
        EconAff => "Assuntos económicos",
        Education => "Educação",
        Electricity => "Atividades relacionadas com a eletricidade",
        EnvPro => "Proteção ambiental",
        GasHeat => "Produção, transporte ou distribuição de gás ou de calor",
        GasOil => "Extração de gás ou de petróleo",
        GenPub => "Serviços públicos das administrações públicas",
        HcAm => "Habitação e equipamentos coletivos",
        Health => "Saúde",
        Port => "Atividades portuárias",
        Post => "Serviços postais",
        PubOs => "Segurança e ordem pública",
        Rail => "Serviços ferroviários",
        Rcr => "Atividades recreativas, culturais e religiosas",
        SocPro => "Proteção social",
        SolidFuel => "Prospeção e extração de carvão ou de outros combustíveis sólidos",
        Urttb => "Serviços urbanos de caminho de ferro, de elétricos, de tróleis ou de autocarros",
        Water => "Atividades relacionadas com a água",
    }
}
