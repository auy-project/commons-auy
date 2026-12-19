# commons_auy::telemetry_otel

Adaptador OTLP opcional: exporter gRPC via Collector, sampler head e subscriber instalado apenas pelo composition root.

```toml
[dependencies]
commons-auy = { version = "0.1.0", features = ["otlp"] }
```

Sem a feature `otlp`, o namespace expõe apenas configuração e `Guard::Disabled`, sem subscriber, exporter ou runtime.

Documentação: [docs.rs](https://docs.rs/commons-auy/0.1.0/commons_auy/telemetry_otel/) · [repositório](https://github.com/auy-project/commons-auy).

Este diretório documenta o namespace `commons_auy::telemetry_otel`; o único crate publicado é `commons-auy`. O contrato completo, o guia de uso e as decisões ficam no repositório.

Licença: Apache-2.0 OU MIT.
