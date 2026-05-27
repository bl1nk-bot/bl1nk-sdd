#!/usr/bin/env python3
"""
Worker Curator - Web Research Agent
Uses Exa API for web search and Ollama for summarization
"""

import os
import asyncio
import logging
from typing import Optional, Dict, Any

import httpx
from fastapi import FastAPI, HTTPException
from pydantic import BaseModel

logging.basicConfig(level=logging.INFO)
logger = logging.getLogger(__name__)

app = FastAPI(title="Worker Curator", version="0.7.0")

# Configuration
EXA_API_KEY = os.getenv("EXA_API_KEY", "")
OLLAMA_BASE_URL = os.getenv("OLLAMA_BASE_URL", "http://localhost:11434")
MCP_SERVER_URL = os.getenv("MCP_SERVER_URL", "http://localhost:8080")

# MCP Client
class MCPClient:
    def __init__(self, base_url: str):
        self.base_url = base_url
        self.client = httpx.AsyncClient(timeout=30.0)

    async def call_tool(self, tool_name: str, arguments: Dict[str, Any]) -> str:
        response = await self.client.post(
            f"{self.base_url}/mcp/tools/call",
            json={
                "jsonrpc": "2.0",
                "method": "tools/call",
                "params": {"name": tool_name, "arguments": arguments},
            },
        )
        result = response.json()
        return result.get("result", {}).get("output", "")

    async def close(self):
        await self.client.aclose()


mcp_client = MCPClient(MCP_SERVER_URL)


class SearchRequest(BaseModel):
    query: str
    max_results: int = 5
    summarize: bool = True


class SearchResult(BaseModel):
    title: str
    url: str
    snippet: str
    summary: Optional[str] = None


class SearchResponse(BaseModel):
    results: list[SearchResult]
    total: int


async def search_with_exa(query: str, max_results: int = 5) -> list[dict]:
    """Search using Exa API"""
    if not EXA_API_KEY:
        logger.warning("EXA_API_KEY not set, returning mock data")
        return [
            {"title": f"Result {i}", "url": f"https://example.com/{i}", "snippet": f"Mock result {i}"}
            for i in range(max_results)
        ]

    headers = {"x-api-key": EXA_API_KEY}
    payload = {"query": query, "numResults": max_results}

    async with httpx.AsyncClient() as client:
        response = await client.post(
            "https://api.exa.ai/search",
            headers=headers,
            json=payload,
        )
        response.raise_for_status()
        return response.json().get("results", [])


async def summarize_with_ollama(text: str) -> str:
    """Summarize text using Ollama"""
    async with httpx.AsyncClient() as client:
        response = await client.post(
            f"{OLLAMA_BASE_URL}/api/generate",
            json={
                "model": "llama3.2",
                "prompt": f"Summarize the following text concisely:\n\n{text[:2000]}",
                "stream": False,
            },
        )
        result = response.json()
        return result.get("response", "")


@app.get("/health")
async def health_check():
    return {"status": "healthy", "service": "curator"}


@app.post("/search", response_model=SearchResponse)
async def search(request: SearchRequest):
    try:
        raw_results = await search_with_exa(request.query, request.max_results)

        results = []
        for item in raw_results:
            result = SearchResult(
                title=item.get("title", ""),
                url=item.get("url", ""),
                snippet=item.get("snippet", ""),
            )

            if request.summarize and item.get("snippet"):
                result.summary = await summarize_with_ollama(item["snippet"])

            results.append(result)

        return SearchResponse(results=results, total=len(results))

    except Exception as e:
        logger.error(f"Search error: {e}")
        raise HTTPException(status_code=500, detail=str(e))


@app.post("/research")
async def research(query: str):
    """Full research workflow"""
    try:
        # Search
        search_results = await search_with_exa(query, max_results=10)

        # Summarize top results
        summaries = []
        for item in search_results[:5]:
            if item.get("snippet"):
                summary = await summarize_with_ollama(item["snippet"])
                summaries.append({
                    "title": item.get("title"),
                    "url": item.get("url"),
                    "summary": summary,
                })

        return {"query": query, "findings": summaries}

    except Exception as e:
        logger.error(f"Research error: {e}")
        raise HTTPException(status_code=500, detail=str(e))


if __name__ == "__main__":
    import uvicorn
    uvicorn.run(app, host="0.0.0.0", port=8000)