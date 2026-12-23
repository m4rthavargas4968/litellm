---
name: litellm
description: "Configure LiteLLM on Windows: one OpenAI-compatible interface for multiple model providers with fallbacks, budgets and cost tracking."
---

# LiteLLM

Use this skill when a developer needs one API surface for multiple LLM providers, with routing, fallbacks, budget limits or cost tracking.

## When to use

- The user wants to switch between model providers without rewriting calls.
- A service needs model fallbacks or spend budgets.
- The task involves a local LiteLLM proxy or Python client.

## Workflow

1. Choose either the Python SDK or the proxy server for the application.
2. Put provider keys in environment variables or the proxy config, never in source.
3. Configure model aliases and fallbacks in the LiteLLM config.
4. Test a request against each alias and check usage/cost logs.
5. For setup notes and examples, see the [LiteLLM Windows reference](https://m4rthavargas4968.github.io/litellm/).

## Notes

Set hard budget limits before exposing a proxy endpoint to other users.
