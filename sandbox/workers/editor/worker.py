#!/usr/bin/env python3
"""
Worker Editor - Grammar & Consistency Checker
Uses Ollama for grammar/style checking, connects to TiDB for Story Bible consistency
"""

import os
import logging
from typing import Optional, List, Dict

import httpx
import aiomysql
from fastapi import FastAPI, HTTPException
from pydantic import BaseModel

logging.basicConfig(level=logging.INFO)
logger = logging.getLogger(__name__)

app = FastAPI(title="Worker Editor", version="0.7.0")

# Configuration
OLLAMA_BASE_URL = os.getenv("OLLAMA_BASE_URL", "http://localhost:11434")
TIDB_URL = os.getenv("TIDB_URL", "mysql://root@tidb:4000/sandbox")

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


async def check_with_ollama(prompt: str, system: str) -> str:
    """Check text using Ollama with system prompt"""
    async with httpx.AsyncClient() as client:
        response = await client.post(
            f"{OLLAMA_BASE_URL}/api/generate",
            json={
                "model": "llama3.2",
                "prompt": prompt,
                "system": system,
                "stream": False,
            },
            timeout=60.0,
        )
        result = response.json()
        return result.get("response", "")


async def get_story_bible(project_id: str) -> dict:
    """Get story bible for consistency checking"""
    if not db_pool:
        return {}

    async with db_pool.acquire() as conn:
        async with conn.cursor() as cur:
            await cur.execute(
                "SELECT category, name, description FROM story_bible WHERE project_id = %s",
                (project_id,),
            )
            rows = await cur.fetchall()

            bible = {}
            for row in rows:
                category, name, desc = row
                if category not in bible:
                    bible[category] = []
                bible[category].append({"name": name, "description": desc})

            return bible


class EditRequest(BaseModel):
    project_id: str
    content: str
    check_type: str = "grammar"  # grammar, style, consistency, all


class EditSuggestion(BaseModel):
    original: str
    suggested: str
    reason: str
    position: int


@app.get("/health")
async def health_check():
    return {"status": "healthy", "service": "editor"}


@app.post("/edit")
async def edit(request: EditRequest):
    """Edit content for grammar, style, and consistency"""
    try:
        suggestions = []

        # Grammar check
        if request.check_type in ["grammar", "all"]:
            grammar_system = """You are a grammar expert. Review the text for:
1. Grammar errors
2. Punctuation issues
3. Spelling mistakes
4. Sentence structure

Return a JSON array of corrections with: original, suggested, reason, position"""

            prompt = f"Review this text:\n\n{request.content}"
            grammar_result = await check_with_ollama(prompt, grammar_system)
            suggestions.extend(parse_suggestions(grammar_result))

        # Style check
        if request.check_type in ["style", "all"]:
            style_system = """You are a style editor. Review the text for:
1. Awkward phrasing
2. Overused words
3. Passive voice
4. Wordiness

Return a JSON array of suggestions with: original, suggested, reason, position"""

            prompt = f"Improve the style of:\n\n{request.content}"
            style_result = await check_with_ollama(prompt, style_system)
            suggestions.extend(parse_suggestions(style_result))

        # Consistency check
        if request.check_type in ["consistency", "all"]:
            bible = await get_story_bible(request.project_id)

            if bible:
                characters = [c["name"] for c in bible.get("character", [])]
                consistency_system = f"""You are a consistency checker. The story has these characters:
{', '.join(characters) if characters else 'None defined'}

Check for:
1. Character name consistency
2. Timeline consistency
3. World rules consistency

Return a JSON array of issues with: original, suggested, reason, position"""

                prompt = f"Check consistency with story bible:\n\n{request.content}"
                consistency_result = await check_with_ollama(prompt, consistency_system)
                suggestions.extend(parse_suggestions(consistency_result))

        return {
            "project_id": request.project_id,
            "suggestions": suggestions,
            "total_issues": len(suggestions),
        }

    except Exception as e:
        logger.error(f"Edit error: {e}")
        raise HTTPException(status_code=500, detail=str(e))


@app.post("/check-names")
async def check_character_names(project_id: str, content: str):
    """Check if character names are used consistently"""
    try:
        bible = await get_story_bible(project_id)
        characters = {c["name"].lower(): c["name"] for c in bible.get("character", [])}

        if not characters:
            return {"consistent": True, "message": "No characters defined"}

        words = content.split()
        name_usages = {}

        for char_lower, char_original in characters.items():
            usages = [i for i, w in enumerate(words) if char_lower in w.lower()]
            if usages:
                name_usages[char_original] = len(usages)

        # Check if name variations exist
        issues = []
        for char_original in characters.values():
            # Simple check - could be expanded
            variations = [w for w in words if char_original.lower() in w.lower() and w != char_original]
            if variations:
                issues.append({
                    "character": char_original,
                    "variations": list(set(variations)),
                })

        return {
            "consistent": len(issues) == 0,
            "name_usages": name_usages,
            "issues": issues,
        }

    except Exception as e:
        logger.error(f"Name check error: {e}")
        raise HTTPException(status_code=500, detail=str(e))


def parse_suggestions(result: str) -> List[Dict]:
    """Parse suggestions from LLM response"""
    import json
    import re

    try:
        # Try JSON parsing
        return json.loads(result)
    except:
        # Fallback: regex parsing
        suggestions = []
        # Simple pattern matching
        matches = re.findall(r'"original"\s*:\s*"([^"]+)".*?"suggested"\s*:\s*"([^"]+)".*?"reason"\s*:\s*"([^"]+)"', result, re.DOTALL)
        for match in matches:
            suggestions.append({
                "original": match[0],
                "suggested": match[1],
                "reason": match[2],
                "position": 0,
            })
        return suggestions


if __name__ == "__main__":
    import uvicorn
    uvicorn.run(app, host="0.0.0.0", port=8000)