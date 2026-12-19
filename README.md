# Contrato Público

**Português** · [English](README.en.md)

O [contratopublico.pt](https://contratopublico.pt/) é um serviço de pesquisa de contratos públicos realizados em Portugal que agrega dados do [Portal BASE](https://www.base.gov.pt/base4)[^1], disponibilizando-os numa plataforma muito mais fácil de usar, rápida e intuitiva.

[^1]: Sem qualquer ligação ao Governo de Portugal ou ao IMPIC.

<p>
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset=".github/screenshots/search-dark.webp">
    <img alt="Pesquisa de contratos" src=".github/screenshots/search-light.webp">
  </picture>
</p>

O Portal BASE oficial apresenta um desempenho muito fraco, mesmo para pesquisas simples de contratos, podendo algumas ultrapassar os 50 segundos ou até falhar. No contratopublico.pt, as mesmas pesquisas devolvem resultados em [milissegundos](docs/BENCHMARKS.md).

A pesquisa também é mais intuitiva e acessível, com resultados automáticos enquanto escreves, descrições dos termos técnicos menos conhecidos e uma interface mais apelativa e funcional.

Cada contrato tem a sua própria página, com todos os seus detalhes.

<p>
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset=".github/screenshots/contract-dark.webp">
    <img alt="Página de contrato" src=".github/screenshots/contract-light.webp">
  </picture>
</p>

As entidades também podem ser pesquisadas diretamente, tal como os contratos.

<p>
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset=".github/screenshots/entity-search-dark.webp">
    <img alt="Pesquisa de entidades" src=".github/screenshots/entity-search-light.webp">
  </picture>
</p>

Cada entidade tem a sua própria página, que junta todos os seus contratos e mostra estatísticas em gráficos e listas, como o valor gasto ou recebido ao longo do tempo e por tipo de contrato/procedimento, as entidades com quem mais contratou e os seus maiores contratos.

<p>
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset=".github/screenshots/entity-dark.webp">
    <img alt="Página de entidade" src=".github/screenshots/entity-light.webp">
  </picture>
</p>

## Contribuir

Para a lista completa de funcionalidades planeadas, consulta as [issues](https://github.com/chicoferreira/contratopublico/issues). Contribuições são bem-vindas. Caso tenhas sugestões ou novas ideias, descreve-as numa issue, ou, se te sentires à vontade para as implementar, não hesites em mandar um PR. A documentação técnica está na pasta [docs](docs/), e podes começar pelo guia de [desenvolvimento](docs/DEVELOPMENT.md).

## Licença

Consulta a licença em [LICENSE](LICENSE).
