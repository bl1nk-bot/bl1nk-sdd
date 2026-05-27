#!/usr/bin/env python3
"""
Worker Writer - Content Writing Agent
Uses Ollama for text generation, connects to TiDB for Story Bible, R2 for drafts
"""

import os
import logging
from typing import Optional, List

import httpx
import aiomysql
import boto3
from botocore.config import Config
from fastapi import FastAPI, HTTPException
from pydantic import BaseModel

logging.basicConfig(level=logging.INFO)
logger = logging.getLogger(__name__)

app = FastAPI(title="Worker Writer", version="0.7.0")

# Configuration
OLLAMA_BASE_URL = os.getenv("OLLAMA_BASE_URL", "http://localhost:11434")
TIDB_URL = os.getenv("TIDB_URL", "mysql://root@tidb:4000/sandbox")
R2_ENDPOINT = os.getenv("R2_ENDPOINT", "http://localhost:9000")
R2_ACCESS_KEY = os.getenv("R2_ACCESS_KEY", "sandbox")
R2_SECRET_KEY = os.getenv("R2_SECRET_KEY", "sandbox123")
R2_BUCKET = "sandbox-uploads"

# R2/S3 Client
s3_client = boto3.client(
    "s3",
    endpoint_url=R2_ENDPOINT,
    aws_access_key_id=R2_ACCESS_KEY,
    aws_secret_access_key=R2_SECRET_KEY,
    config=Config(signature_version="s3v4"),
)

# Database pool
db_pool: Optional[aiomysql.Pool] = None


@app.on_event("startup")
async def startup():
    global db_pool
    try:
        db_pool = await aiomysql.create_pool(
            host="tidb",
            port=4000,
            user="root",
            db="sandbox",
            autocommit=True,
        )
        logger.info("Connected to TiDB")
    except Exception as e:
        logger.warning(f"TiDB connection failed: {e}")


@app.on_event("shutdown")
async def shutdown():
    if db_pool:
        db_pool.close()
        await db_pool.wait_closed()


async def generate_with_ollama(prompt: str, model: str = "llama3.2") -> str:
    """Generate text using Ollama"""
    async with httpx.AsyncClient() as client:
        response = await client.post(
            f"{OLLAMA_BASE_URL}/api/generate",
            json={
                "model": model,
                "prompt": prompt,
                "stream": False,
            },
            timeout=120.0,
        )
        result = response.json()
        return result.get("response", "")


async def get_story_bible(project_id: str) -> dict:
    """Get story bible context from TiDB"""
    if not db_pool:
        return {}

    async with db_pool.acquire() as conn:
        async with conn.cursor() as cur:
            await cur.execute(
                "SELECT category, name, description FROM story_bible WHERE project_id = %s",
                (project_id,),
            )
            rows = await cur.fetchall()

            bible = {"characters": [], "locations": [], "events": [], "lore": []}
            for row in rows:
                category, name, desc = row
                if category == "character":
                    bible["characters"].append({"name": name, "description": desc})
                elif category == "location":
                    bible["locations"].append({"name": name, "description": desc})
                elif category == "event":
                    bible["events"].append({"name": name, "description": desc})
                elif category == "lore":
                    bible["lore"].append({"name": name, "description": desc})

            return bible


def save_draft_to_r2(content: str, project_id: str, filename: str) -> str:
    """Save draft to R2"""
    try:
        key = f"drafts/{project_id}/{filename}"
        s3_client.put_object(
            Bucket=R2_BUCKET,
            Key=key,
            Body=content.encode("utf-8"),
            ContentType="text/markdown",
        )
        return f"{R2_ENDPOINT}/{R2_BUCKET}/{key}"
    except Exception as e:
        logger.error(f"R2 save error: {e}")
        return ""


class WriteRequest(BaseModel):
    project_id: str
    chapter: Optional[str] = None
    prompt: str
    style: str = "narrative"


@app.get("/health")
async def health_check():
    return {"status": "healthy", "service": "writer"}


@app.post("/write")
async def write(request: WriteRequest):
    """Write content based on prompt and story bible"""
    try:
        # Get story bible context
        bible = await get_story_bible(request.project_id)

        # Build context prompt
        context_parts = []
        if bible.get("characters"):
            chars = ", ".join([f"{c['name']}" for c in bible["characters"][:5]])
            context_parts.append(f"Characters: {chars}")
        if bible.get("locations"):
            locs = ", ".join([f"{l['name']}" for l in bible["locations"][:5]])
            context_parts.append(f"Locations: {locs}")

        context = "\n".join(context_parts)

        prompt = f"""Write content for the following request.

Story Context:
{context or 'No specific story context'}

Request: {request.prompt}

Style: {request.style}

Write engaging, well-structured content that respects the story bible context."""

        content = await generate_with_ollama(prompt)

        # Save to R2
        filename = f"chapter_{request.chapter or 'draft'}.md"
        url = save_draft_to_r2(content, request.project_id, filename)

        return {
            "project_id": request.project_id,
            "content": content,
            "saved_url": url,
            "word_count": len(content.split()),
        }

    except Exception as e:
        logger.error(f"Write error: {e}")
        raise HTTPException(status_code=500, detail=str(e))


@app.post("/continue")
async def continue_writing(project_id: str, last_section: str, direction: str = "forward"):
    """Continue writing from a section"""
    try:
        bible = await get_story_bible(project_id)

        prompt = f"""Continue the following section in the {direction} direction.

Previous Section:
{last_section}

Story Context:
Characters: {', '.join([c['name'] for c in bible.get('characters', [])[:3]])}
Locations: {', '.join([l['name'] for l in bible.get('locations', [])[:3]])}

Write a natural continuation that flows from the previous section."""

        content = await generate_with_ollama(prompt)

        filename = f"continuation_{direction}.md"
        url = save_draft_to_r2(content, project_id, filename)

        return {
            "content": content,
            "saved_url": url,
        }

    except Exception as e:
        logger.error(f"Continue error: {e}")
        raise HTTPException(status_code=500, detail=str(e))


if __name__ == "__main__":
    import uvicorn
    uvicorn.run(app, host="0.0.0.0", port=8000)