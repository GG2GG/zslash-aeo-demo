#!/bin/bash

echo "🚀 Starting AEO Platform..."

# Start containers in background (force build to pick up code changes)
docker-compose up -d --build

echo "⏳ Waiting for Ollama to be ready..."
until curl -s http://localhost:11434/api/tags > /dev/null; do
    sleep 2
    echo -n "."
done
echo " Done!"

echo "📥 Pulling embedding model (nomic-embed-text)..."
docker-compose exec ollama ollama pull nomic-embed-text

echo "📥 Pulling generation model (llama3)..."
docker-compose exec ollama ollama pull llama3

echo "✅ AEO Platform is ready!"
echo "👉 Dashboard: http://localhost:3000"
echo "📝 Logs: docker-compose logs -f app"
