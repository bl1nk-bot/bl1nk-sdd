#!/bin/bash
# sandbox/scripts/setup_envs.sh
# Automate Python venv setup for all workers

set -e

WORKERS_DIR="sandbox/workers"
echo "🔍 Setting up virtual environments for workers in $WORKERS_DIR..."

for worker in "$WORKERS_DIR"/*; do
    if [ -d "$worker" ] && [ -f "$worker/requirements.txt" ]; then
        echo "📦 Setting up $worker..."
        cd "$worker"
        python3 -m venv .venv
        source .venv/bin/activate
        pip install --upgrade pip
        pip install -r requirements.txt
        deactivate
        cd - > /dev/null
        echo "✅ $worker setup complete."
    fi
done

echo "🎉 All worker environments initialized."
