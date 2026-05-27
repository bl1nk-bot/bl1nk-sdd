#!/usr/bin/env python3
"""
Worker Dream - Creative Ideation Agent
Uses Ollama for creative text generation and R2 for asset storage
"""

import os
import asyncio
import logging
from typing import Optional, List, Dict, Any

import httpx
import boto3
from botocore.config import Config
from fastapi import FastAPI, HTTPException
from pydantic import BaseModel

logging.basicConfig(level=logging.INFO)
logger = logging.getLogger(__name__)

app = FastAPI(title="Worker Dream", version="0.7.0")

# Configuration
OLLAMA_BASE_URL = os.getenv("OLLAMA_BASE_URL", "http://localhost:11434")
R2_ENDPOINT = os.getenv("R2_ENDPOINT", "http://localhost:9000")
R2_ACCESS_KEY = os.getenv("R2_ACCESS_KEY", "sandbox")
R2_SECRET_KEY = os.getenv("R2_SECRET_KEY", "sandbox123")
R2_BUCKET = "sandbox-assets"

# R2/S3 Client
s3_client = boto3.client(
    "s3",
    endpoint_url=R2_ENDPOINT,
    aws_access_key_id=R2_ACCESS_KEY,
    aws_secret_access_key=R2_SECRET_KEY,
    config=Config(signature_version="s3v4"),
)


class IdeationRequest(BaseModel):
    theme: str
    context: Optional[str] = None
    num_ideas: int = 5
    creative_mode: str = "balanced"


class Idea(BaseModel):
    title: str
    description: str
    tags: List[str]
    assets_url: Optional[str] = None


async def generate_with_ollama(prompt: str, model: str = "llama3.2") -> str:
    """Generate text using Ollama"""
    async with httpx.AsyncClient() as client:
        response = await client.post(
            f"{OLLAMA_BASE_URL}/api/generate",
            json={
                "model": model,
                "prompt": prompt,
                "stream": False,
                "options": {
                    "temperature": 0.8,
                    "top_p": 0.9,
                },
            },
            timeout=60.0,
        )
        result = response.json()
        return result.get("response", "")


def save_asset_to_r2(content: str, filename: str) -> str:
    """Save generated asset to R2"""
    try:
        s3_client.put_object(
            Bucket=R2_BUCKET,
            Key=f"dreams/{filename}",
            Body=content.encode("utf-8"),
            ContentType="text/plain",
        )
        return f"{R2_ENDPOINT}/{R2_BUCKET}/dreams/{filename}"
    except Exception as e:
        logger.error(f"R2 save error: {e}")
        return ""


@app.get("/health")
async def health_check():
    return {"status": "healthy", "service": "dream"}


@app.post("/ideate")
async def ideate(request: IdeationRequest):
    """Generate creative ideas based on theme"""
    try:
        prompt = f"""You are a creative brainstorm assistant. Generate {request.num_ideas} creative ideas for the following theme: {request.theme}

Context: {request.context or 'No additional context'}

For each idea, provide:
- A compelling title
- A brief description (2-3 sentences)
- 3-5 relevant tags

Format as JSON array."""

        response = await generate_with_ollama(prompt)

        # Parse response (simple JSON parsing)
        import json
        try:
            ideas_data = json.loads(response)
        except:
            # Fallback: create ideas from text
            ideas_data = [{"title": f"Idea {i+1}", "description": response, "tags": ["creative"]} for i in range(request.num_ideas)]

        ideas = []
        for i, idea_data in enumerate(ideas_data[:request.num_ideas]):
            idea = Idea(
                title=idea_data.get("title", f"Idea {i+1}"),
                description=idea_data.get("description", ""),
                tags=idea_data.get("tags", []),
            )

            # Save description as asset if significant
            if len(idea.description) > 100:
                filename = f"{request.theme.replace(' ', '_')}_{i+1}.txt"
                idea.assets_url = save_asset_to_r2(idea.description, filename)

            ideas.append(idea)

        return {
            "theme": request.theme,
            "ideas": [idea.model_dump() for idea in ideas],
            "total": len(ideas),
        }

    except Exception as e:
        logger.error(f"Ideation error: {e}")
        raise HTTPException(status_code=500, detail=str(e))


@app.post("/brainstorm")
async def brainstorm(topic: str, constraints: Optional[List[str]] = None):
    """Brainstorm with constraints"""
    try:
        constraints_text = "\n".join([f"- {c}" for c in (constraints or [])])

        prompt = f"""Brainstorm creative solutions for: {topic}

Constraints:
{constraints_text or 'No specific constraints'}

Generate a comprehensive brainstorm with:
1. Multiple angles/approaches
2. Risk assessment
3. Implementation ideas
4. Potential challenges"""

        response = await generate_with_ollama(prompt)

        # Save to R2
        filename = f"brainstorm_{topic.replace(' ', '_')}.md"
        url = save_asset_to_r2(response, filename)

        return {
            "topic": topic,
            "brainstorm": response,
            "saved_url": url,
        }

    except Exception as e:
        logger.error(f"Brainstorm error: {e}")
        raise HTTPException(status_code=500, detail=str(e))


@app.post("/story-seed")
async def story_seed(genre: str, premise: str):
    """Generate story seeds/hooks"""
    try:
        prompt = f"""Generate 3 compelling story seeds/hooks for a {genre} story.

Premise: {premise}

Each seed should include:
- Hook: A compelling opening that grabs attention
- Conflict: The main tension/conflict
- Character hint: One memorable character

Format as detailed paragraphs."""

        response = await generate_with_ollama(prompt)

        # Save to R2
        filename = f"story_seed_{genre}.md"
        url = save_asset_to_r2(response, filename)

        return {
            "genre": genre,
            "premise": premise,
            "seeds": response,
            "saved_url": url,
        }

    except Exception as e:
        logger.error(f"Story seed error: {e}")
        raise HTTPException(status_code=500, detail=str(e))


if __name__ == "__main__":
    import uvicorn
    uvicorn.run(app, host="0.0.0.0", port=8000)