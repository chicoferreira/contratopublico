# Contrato Público (Public Contracts)

[Português](README.md) · **English**

[contratopublico.pt](https://contratopublico.pt/) is a search service for public contracts executed in Portugal. It aggregates data from the official government website [Portal BASE](https://www.base.gov.pt/base4)[^1], making it available on a platform that is far more usable, faster and more intuitive.

[^1]: Not affiliated in any way with the Government of Portugal or IMPIC.

<p>
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset=".github/screenshots/search-dark.webp">
    <img alt="Contract search" src=".github/screenshots/search-light.webp">
  </picture>
</p>

The official Portal BASE has very poor performance, even for simple contract searches, some of which can take over 50 seconds or even fail. On contratopublico.pt, the same searches return results in [milliseconds](docs/BENCHMARKS.md).

Search is also more intuitive and accessible, with automatic results as you type, descriptions of less familiar technical terms and a more appealing and functional interface.

Each contract has its own page, with all its details.

<p>
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset=".github/screenshots/contract-dark.webp">
    <img alt="Contract page" src=".github/screenshots/contract-light.webp">
  </picture>
</p>

Entities can also be searched directly, just like contracts.

<p>
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset=".github/screenshots/entity-search-dark.webp">
    <img alt="Entity search" src=".github/screenshots/entity-search-light.webp">
  </picture>
</p>

Each entity has its own page, which brings together all its contracts and shows statistics in charts and lists, such as the amount spent or received over time and by contract/procedure type, the entities it contracted with most and its biggest contracts.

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
