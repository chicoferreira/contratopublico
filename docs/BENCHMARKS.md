# Benchmarks

How long contratopublico.pt and [Portal BASE](https://www.base.gov.pt/base4) take to answer some popular queries.

| Page            | Query                                                   | contratopublico.pt                   | Portal BASE                      |
| --------------- | ------------------------------------------------------- | ------------------------------------ | -------------------------------- |
| Contract search | Search `medicamentos`                                   | [**0.32 ± 0.05 s**][c-text]          | [27.8 ± 32.1 s][b-text]          |
| Contract search | Search `limpeza`                                        | [**0.28 ± 0.05 s**][c-text-2]        | [13.2 ± 11.4 s][b-text-2]        |
| Contract search | Contracting entity `506362299`                          | [**0.22 ± 0.05 s**][c-contracting]   | [52.7 ± 46.6 s][b-contracting]   |
| Contract search | Contracted entity `501506543`                           | [**0.24 ± 0.05 s**][c-contracted-1]  | [39.3 ± 30.0 s][b-contracted-1]  |
| Contract search | Contracted entity `504615947`                           | [**0.23 ± 0.07 s**][c-contracted-2]  | [53.7 ± 41.3 s][b-contracted-2]  |
| Contract search | CPV `33600000-6`                                        | [**0.24 ± 0.04 s**][c-cpv]           | [51.0 ± 39.6 s][b-cpv]           |
| Contract search | Price ≥ 1M€ published in 2025                           | [**0.30 ± 0.07 s**][c-price]         | [28.3 ± 34.4 s][b-price]         |
| Contract search | Search `limpeza`, contracting entity `508481287`, 2025+ | [**0.39 ± 0.06 s**][c-combined]      | [38.0 ± 40.5 s][b-combined]      |
| Entity search   | Search `Município de Lisboa`                            | [**0.27 ± 0.05 s**][c-entity-search] | [37.8 ± 36.6 s][b-entity-search] |
| Entity page     | `500051070`                                             | [**0.76 ± 0.08 s**][c-entity]        | [27.7 ± 27.7 s][b-entity]        |
| Contract page   | `11724697`                                              | [**0.12 ± 0.02 s**][c-contract]      | [7.9 ± 7.6 s][b-contract]        |

Benchmark done on 18/12/2026. Each time is the mean ± standard deviation of 20 runs.

The results show the time the request took to complete, so network latency is included on both sides.

On contratopublico.pt the request is done with cold caches, achieved by restarting Meilisearch and PostgreSQL and emptying the Linux page cache before every request. In reality, the caches are warm, so requests are much faster, as the [table below](#without-network-latency-on-contratopublicopt) shows.

Portal BASE is completely unreliable, so the benchmark was run over a whole day, with a run of these endpoints each hour, with requests 20 seconds apart. Even so, about a third of the requests failed. The times above only include the ones that succeeded.

## Without network latency on contratopublico.pt

| Page            | Query                                                   | Cold        | Warm       |
| --------------- | ------------------------------------------------------- | ----------- | ---------- |
| Contract search | Search `medicamentos`                                   | 220 ± 49 ms | 16 ± 10 ms |
| Contract search | Search `limpeza`                                        | 153 ± 51 ms | 19 ± 10 ms |
| Contract search | Contracting entity `506362299`                          | 99 ± 42 ms  | 7 ± 4 ms   |
| Contract search | Contracted entity `501506543`                           | 107 ± 41 ms | 9 ± 6 ms   |
| Contract search | Contracted entity `504615947`                           | 113 ± 49 ms | 9 ± 6 ms   |
| Contract search | CPV `33600000-6`                                        | 118 ± 39 ms | 10 ± 6 ms  |
| Contract search | Price ≥ 1M€ published in 2025                           | 168 ± 49 ms | 12 ± 8 ms  |
| Contract search | Search `limpeza`, contracting entity `508481287`, 2025+ | 263 ± 50 ms | 13 ± 8 ms  |
| Entity search   | Search `Município de Lisboa`                            | 139 ± 37 ms | 8 ± 4 ms   |
| Entity page     | `500051070`                                             | 635 ± 79 ms | 19 ± 3 ms  |
| Contract page   | `11724697`                                              | 4 ± 2 ms    | 2 ± 1 ms   |

These times come from the backend logs, and measure the time between receiving the request and sending the response. The cold times come from the same requests as the first table, and the warm times from sending the same requests again without restarting anything.

[c-text]: https://contratopublico.pt/?query=medicamentos
[c-text-2]: https://contratopublico.pt/?query=limpeza
[c-contracting]: https://contratopublico.pt/?contracting=506362299
[c-contracted-1]: https://contratopublico.pt/?contracted=501506543
[c-contracted-2]: https://contratopublico.pt/?contracted=504615947
[c-cpv]: https://contratopublico.pt/?cpvs=33600000-6
[c-price]: https://contratopublico.pt/?minPrice=100000000&startPublicationDate=2025-01-01&endPublicationDate=2025-12-31
[c-combined]: https://contratopublico.pt/?query=limpeza&contracting=508481287&startPublicationDate=2025-01-01
[c-entity-search]: https://contratopublico.pt/entity?query=Munic%C3%ADpio+de+Lisboa
[c-entity]: https://contratopublico.pt/entity/500051070
[c-contract]: https://contratopublico.pt/contract/11724697
[b-text]: https://www.base.gov.pt/Base4/pt/pesquisa/?type=contratos&texto=medicamentos&tipo=0&tipocontrato=0&cpv=&aqinfo=&adjudicante=&adjudicataria=&sel_price=price_c1&desdeprecocontrato=&ateprecocontrato=&desdeprecoefectivo=&ateprecoefectivo=&desdeprazoexecucao=&ateprazoexecucao=&sel_date=date_c1&desdedatacontrato=&atedatacontrato=&desdedatapublicacao=&atedatapublicacao=&desdedatafecho=&atedatafecho=&pais=0&distrito=0&concelho=0
[b-text-2]: https://www.base.gov.pt/Base4/pt/pesquisa/?type=contratos&texto=limpeza&tipo=0&tipocontrato=0&cpv=&aqinfo=&adjudicante=&adjudicataria=&sel_price=price_c1&desdeprecocontrato=&ateprecocontrato=&desdeprecoefectivo=&ateprecoefectivo=&desdeprazoexecucao=&ateprazoexecucao=&sel_date=date_c1&desdedatacontrato=&atedatacontrato=&desdedatapublicacao=&atedatapublicacao=&desdedatafecho=&atedatafecho=&pais=0&distrito=0&concelho=0
[b-contracting]: https://www.base.gov.pt/Base4/pt/pesquisa/?type=contratos&texto=&tipo=0&tipocontrato=0&cpv=&aqinfo=&adjudicante=506362299&adjudicataria=&sel_price=price_c1&desdeprecocontrato=&ateprecocontrato=&desdeprecoefectivo=&ateprecoefectivo=&desdeprazoexecucao=&ateprazoexecucao=&sel_date=date_c1&desdedatacontrato=&atedatacontrato=&desdedatapublicacao=&atedatapublicacao=&desdedatafecho=&atedatafecho=&pais=0&distrito=0&concelho=0
[b-contracted-1]: https://www.base.gov.pt/Base4/pt/pesquisa/?type=contratos&texto=&tipo=0&tipocontrato=0&cpv=&aqinfo=&adjudicante=&adjudicataria=501506543&sel_price=price_c1&desdeprecocontrato=&ateprecocontrato=&desdeprecoefectivo=&ateprecoefectivo=&desdeprazoexecucao=&ateprazoexecucao=&sel_date=date_c1&desdedatacontrato=&atedatacontrato=&desdedatapublicacao=&atedatapublicacao=&desdedatafecho=&atedatafecho=&pais=0&distrito=0&concelho=0
[b-contracted-2]: https://www.base.gov.pt/Base4/pt/pesquisa/?type=contratos&texto=&tipo=0&tipocontrato=0&cpv=&aqinfo=&adjudicante=&adjudicataria=504615947&sel_price=price_c1&desdeprecocontrato=&ateprecocontrato=&desdeprecoefectivo=&ateprecoefectivo=&desdeprazoexecucao=&ateprazoexecucao=&sel_date=date_c1&desdedatacontrato=&atedatacontrato=&desdedatapublicacao=&atedatapublicacao=&desdedatafecho=&atedatafecho=&pais=0&distrito=0&concelho=0
[b-cpv]: https://www.base.gov.pt/Base4/pt/pesquisa/?type=contratos&texto=&tipo=0&tipocontrato=0&cpv=33600000-6&aqinfo=&adjudicante=&adjudicataria=&sel_price=price_c1&desdeprecocontrato=&ateprecocontrato=&desdeprecoefectivo=&ateprecoefectivo=&desdeprazoexecucao=&ateprazoexecucao=&sel_date=date_c1&desdedatacontrato=&atedatacontrato=&desdedatapublicacao=&atedatapublicacao=&desdedatafecho=&atedatafecho=&pais=0&distrito=0&concelho=0
[b-price]: https://www.base.gov.pt/Base4/pt/pesquisa/?type=contratos&texto=&tipo=0&tipocontrato=0&cpv=&aqinfo=&adjudicante=&adjudicataria=&sel_price=price_c1&desdeprecocontrato=1000000&ateprecocontrato=&desdeprecoefectivo=&ateprecoefectivo=&desdeprazoexecucao=&ateprazoexecucao=&sel_date=date_c1&desdedatacontrato=&atedatacontrato=&desdedatapublicacao=2025-01-01&atedatapublicacao=2025-12-31&desdedatafecho=&atedatafecho=&pais=0&distrito=0&concelho=0
[b-combined]: https://www.base.gov.pt/Base4/pt/pesquisa/?type=contratos&texto=limpeza&tipo=0&tipocontrato=0&cpv=&aqinfo=&adjudicante=508481287&adjudicataria=&sel_price=price_c1&desdeprecocontrato=&ateprecocontrato=&desdeprecoefectivo=&ateprecoefectivo=&desdeprazoexecucao=&ateprazoexecucao=&sel_date=date_c1&desdedatacontrato=&atedatacontrato=&desdedatapublicacao=2025-01-01&atedatapublicacao=&desdedatafecho=&atedatafecho=&pais=0&distrito=0&concelho=0
[b-entity-search]: https://www.base.gov.pt/Base4/pt/pesquisa/?type=entidades&texto4=Munic%C3%ADpio+de+Lisboa
[b-entity]: https://www.base.gov.pt/Base4/pt/detalhe/?type=entidades&id=3824
[b-contract]: https://www.base.gov.pt/Base4/pt/detalhe/?type=contratos&id=11724697
