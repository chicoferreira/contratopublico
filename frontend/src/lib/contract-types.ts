import type { ContractType } from "$lib/types/api";
import {
  BusFront,
  CalendarClock,
  Ellipsis,
  Handshake,
  HardHat,
  Package,
  Route,
  Users,
} from "@lucide/svelte";
import type { Component } from "svelte";

export const CONTRACT_TYPES: Record<
  ContractType,
  { label: string; description: string; article?: string; icon: Component; color: string }
> = {
  goodsAcquisition: {
    icon: Package,
    color: "text-purple-500",
    label: "Aquisição de Bens Móveis",
    description: "A entidade pública compra bens móveis a um fornecedor.",
    article: "artigo 437.º",
  },
  servicesAcquisition: {
    icon: Handshake,
    color: "text-blue-500",
    label: "Aquisição de Serviços",
    description:
      "A entidade pública adquire a prestação de um ou vários tipos de serviços mediante o pagamento de um preço.",
    article: "artigo 450.º",
  },
  publicWorks: {
    icon: HardHat,
    color: "text-orange-500",
    label: "Empreitadas de Obras Públicas",
    description:
      "Execução, ou conceção e execução, de uma obra pública, como a construção, reabilitação, conservação ou demolição de um imóvel.",
    article: "artigo 343.º",
  },
  goodsLease: {
    icon: CalendarClock,
    color: "text-cyan-500",
    label: "Locação de Bens Móveis",
    description:
      "Um locador proporciona à entidade pública o uso temporário de bens móveis, mediante retribuição.",
    article: "artigo 431.º",
  },
  publicServicesConcession: {
    icon: BusFront,
    color: "text-pink-500",
    label: "Concessão de Serviços Públicos",
    description:
      "Um parceiro gere um serviço público e, em troca, fica com o direito de o explorar, assumindo o risco.",
    article: "artigo 407.º",
  },
  publicWorksConcession: {
    icon: Route,
    color: "text-amber-700",
    label: "Concessão de Obras Públicas",
    description:
      "Um parceiro executa uma obra pública e, em troca, fica com o direito de a explorar, assumindo o risco.",
    article: "artigo 407.º",
  },
  partnership: {
    icon: Users,
    color: "text-indigo-500",
    label: "Sociedade",
    description:
      "A entidade pública cria uma empresa com outros parceiros. Nos dados do Portal BASE, este tipo surge sobretudo em compras comuns.",
  },
  other: {
    icon: Ellipsis,
    color: "text-stone-500",
    label: "Outros",
    description: "Contrato que não se enquadra em nenhum dos outros tipos.",
  },
};
