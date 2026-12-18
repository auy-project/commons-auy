# telemetry-otel-auy

Adaptador OTLP opcional: exporter gRPC via Collector, sampler head e subscriber instalado apenas pelo composition root.

```toml
[dependencies]
telemetry-otel-auy = { version = "0.1.0", features = ["otlp"] }
```

Sem a feature `otlp`, o crate expõe apenas configuração e `Guard::Disabled`, sem subscriber, exporter ou runtime.

Documentação: [docs.rs](https://docs.rs/telemetry-otel-auy/0.1.0/telemetry_otel_auy/) · [repositório](https://github.com/auy-project/commons-auy).

O contrato completo, o guia de uso e as decisões ficam no repositório.

Licença: Apache-2.0 OU MIT.
