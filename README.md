# card-img-gen (Pure Rust)

Pure Rust card image renderer and HTTP API server for Genius Invokation TCG cards (`tiny-skia` + `parley` + `swash` + `resvg` + `axum`), with zero Chrome/Chromium/Node.js/HTML/CSS dependencies.

## Build & Run

```bash
cargo build --release
```

### HTTP Server

```bash
./target/release/card-img-gen serve
# or simply:
./target/release/card-img-gen
```

Endpoints:
- `GET /health` -> `ok`
- `POST /render` -> JSON `{ "id": 1415, "language": "CHS", "renderFormat": "png" }` returning `{ "success": true, "warnings": [], "url": "data:image/png;base64,..." }`

### CLI Single Render

```bash
./target/release/card-img-gen render --id 1415 --lang CHS --out out.png
./target/release/card-img-gen render --id 332005 --lang CHS --out action.png
./target/release/card-img-gen render --id 1503 --lang EN --out venti.png --debug
```

## Docker

```bash
docker compose up --build
```

## Environment Variables

- `PORT`: HTTP listen port (default `3000`)
- `ASSETS_DIR`: Path to `public` assets directory (default `public`)
- `RENDER_CONCURRENCY`: Max concurrent blocking render tasks (default `4`)
- `STATIC_DATA_API_BASE_URL`: Override static data API base URL (default `https://static-data.piovium.org`)
- `ASSETS_MANAGER_OPTIONS`: JSON object (`{ "apiBaseUrl": "..." }`) compatible with previous deployments
- `DATA_CODE_ANALYZER_RESULT_ENDPOINT`: Endpoint for debug code blocks (default `https://play.piovium.org/api/data_code_analyzer_result`)
