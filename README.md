# Run jaeger

```bash
# 4317 for gRPC, 4318 for HTTP
docker run -p 16686:16686 -p 4317:4317 -p 4318:4318 -e COLLECTOR_OTLP_ENABLED=true jaegertracing/all-in-one:latest
```

Access UI at http://localhost:16686
