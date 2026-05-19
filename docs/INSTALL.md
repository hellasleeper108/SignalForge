# Install Guide: macOS Apple Silicon

## Prerequisites

- macOS on Apple Silicon.
- Xcode Command Line Tools.
- Node.js 22 or newer.
- Rust 1.85 or newer.
- Optional: Ollama for local AI.
- Optional: Docker Desktop or Colima for auxiliary services.

## Setup

```bash
cd /Users/humblenode/Projects/SignalForge
npm install
npm run tauri dev -w @signalforge/desktop
```

## Optional Local AI

```bash
brew install ollama
ollama serve
ollama pull llama3.1
ollama pull nomic-embed-text
```

The current MVP exposes the AI panel and local summary command. The next adapter layer should call Ollama for chat and embeddings, then persist vectors through sqlite-vec or Qdrant.

Phase 2 keeps AI local by design. The built-in Ollama plugin manifest points at `http://127.0.0.1:11434`; no external model API is called unless a future provider plugin is explicitly configured.

## Evidence Parsing Notes

Text, CSV, JSON, and HTML files are parsed locally in the current implementation. PDF, OCR, EXIF, and ZIP expansion are represented as local parser adapter boundaries so they can be enabled with sandboxed tools such as Tesseract without changing the ingestion API.

## Optional Services

```bash
docker compose -f docker/docker-compose.yml up -d
```

This starts Qdrant for future vector search experiments without making it mandatory for offline operation.
