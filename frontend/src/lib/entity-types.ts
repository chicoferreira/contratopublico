import type { EntityActivity, EntityType } from "$lib/types/api";

export const ENTITY_TYPES: Record<EntityType, string> = {
  "body-pl": "Organismo de direito público",
  "body-pl-cga":
    "Organismo de direito público, controlado por uma autoridade da administração central",
  "body-pl-la": "Organismo de direito público, controlado por uma autoridade local",
  "body-pl-ra": "Organismo de direito público, controlado por uma autoridade regional",
  cga: "Autoridade da administração central",
  "def-cont": "Contratante do domínio da defesa",
  "eu-ins-bod-ag": "Instituição, órgão ou agência da UE",
  "int-org": "Organização internacional",
  la: "Autoridade local",
  "org-sub": "Organização que adjudica um contrato subvencionado por uma autoridade adjudicante",
  "org-sub-cga":
    "Organização que adjudica um contrato subvencionado por uma autoridade da administração central",
  "org-sub-la": "Organização que adjudica um contrato subvencionado por uma autoridade local",
  "org-sub-ra": "Organização que adjudica um contrato subvencionado por uma autoridade regional",
  "pub-undert": "Empresa pública",
  "pub-undert-cga": "Empresa pública, controlada por uma autoridade da administração central",
  "pub-undert-la": "Empresa pública, controlada por uma autoridade local",
  "pub-undert-ra": "Empresa pública, controlada por uma autoridade regional",
  ra: "Autoridade regional",
  "spec-rights-entity": "Entidade com direitos especiais ou exclusivos",
};

export const ENTITY_ACTIVITIES: Record<EntityActivity, string> = {
  airport: "Atividades aeroportuárias",
  defence: "Defesa",
  "econ-aff": "Assuntos económicos",
  education: "Educação",
  electricity: "Atividades relacionadas com a eletricidade",
  "env-pro": "Proteção ambiental",
  "gas-heat": "Produção, transporte ou distribuição de gás ou de calor",
  "gas-oil": "Extração de gás ou de petróleo",
  "gen-pub": "Serviços públicos das administrações públicas",
  "hc-am": "Habitação e equipamentos coletivos",
  health: "Saúde",
  port: "Atividades portuárias",
  post: "Serviços postais",
  "pub-os": "Segurança e ordem pública",
  rail: "Serviços ferroviários",
  rcr: "Atividades recreativas, culturais e religiosas",
  "soc-pro": "Proteção social",
  "solid-fuel": "Prospeção e extração de carvão ou de outros combustíveis sólidos",
  urttb: "Serviços urbanos de caminho de ferro, de elétricos, de tróleis ou de autocarros",
  water: "Atividades relacionadas com a água",
};
