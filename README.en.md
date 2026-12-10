> [Versão portuguesa](README.md)

# Contrato Público (Public Contracts)

[contratopublico.pt](https://contratopublico.pt/) is a search service for public contracts executed in Portugal. It aggregates data from the official government website [Portal BASE](https://www.base.gov.pt/base4)[^1], making it available on a platform that is far more usable, faster and more intuitive.

[^1]: Not affiliated in any way with the Government of Portugal or IMPIC.

<p>
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset=".github/screenshots/search-dark.webp">
    <img alt="Contract search" src=".github/screenshots/search-light.webp">
  </picture>
</p>

The official Portal BASE [has very poor performance, even for simple contract searches](https://www.base.gov.pt/Base4/pt/pesquisa/?type=contratos&texto=Porto&tipo=0&tipocontrato=0&cpv=&aqinfo=&adjudicante=&adjudicataria=&sel_price=price_c1&desdeprecocontrato=&ateprecocontrato=&desdeprecoefectivo=&ateprecoefectivo=&desdeprazoexecucao=&ateprazoexecucao=&sel_date=date_c1&desdedatacontrato=&atedatacontrato=&desdedatapublicacao=&atedatapublicacao=&desdedatafecho=&atedatafecho=&pais=0&distrito=0&concelho=0), often taking more than 5 seconds per search, and [some queries can take over 50 seconds](https://www.base.gov.pt/Base4/pt/pesquisa/?type=contratos&texto=&tipo=0&tipocontrato=0&cpv=&aqinfo=&adjudicante=Municipio+de+Santo+Tirso&adjudicataria=&sel_price=price_c1&desdeprecocontrato=&ateprecocontrato=&desdeprecoefectivo=&ateprecoefectivo=&desdeprazoexecucao=&ateprazoexecucao=&sel_date=date_c1&desdedatacontrato=&atedatacontrato=&desdedatapublicacao=&atedatapublicacao=&desdedatafecho=&atedatafecho=&pais=0&distrito=0&concelho=0).

On contratopublico.pt, [the same search](https://contratopublico.pt/?query=Porto) and [the search with the same filters](https://contratopublico.pt/?contracting=Municipio+de+Santo+Tirso) return results in milliseconds.

Search is also more intuitive and accessible, with automatic results as you type, descriptions of less familiar technical terms and a more appealing and functional interface.

Each contract has its own page, with all its details.

<p>
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset=".github/screenshots/contract-dark.webp">
    <img alt="Contract page" src=".github/screenshots/contract-light.webp">
  </picture>
</p>

There is also a page for each entity, which brings together all its contracts and shows statistics in charts and lists, such as the amount spent or received over time and by contract/procedure type, the entities it contracted with most and its biggest contracts.

<p>
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset=".github/screenshots/entity-dark.webp">
    <img alt="Entity page" src=".github/screenshots/entity-light.webp">
  </picture>
</p>

## Contributing

For the full list of planned features, check the [issues](https://github.com/chicoferreira/contratopublico/issues). Contributions are welcome. If you have suggestions or new ideas, describe them in an issue, or, if you are comfortable implementing them, feel free to open a PR. The technical documentation is in the [docs](docs/) folder, and you can start with the [development](docs/DEVELOPMENT.md) guide.

## License

Check the license in [LICENSE](LICENSE).
