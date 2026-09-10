// Learn more about clients at https://docs.boundaryml.com/docs/snippets/clients/overview

// ============================================================================
// BASE PROVIDERS — direct clients, used in fallback pools below
// ============================================================================

// OpenAI
client<llm> OpenAI_GPT5 {
  provider openai-responses
  options {
    model "gpt-5.2"
    api_key env.OPENAI_API_KEY
  }
}

client<llm> OpenAI_GPT5Mini {
  provider openai-responses
  retry_policy Exponential
  options {
    model "gpt-5.1-codex"
    api_key env.OPENAI_API_KEY
  }
}

client<llm> OpenAI_GPT5Chat {
  provider openai
  options {
    model "gpt-5"
    api_key env.OPENAI_API_KEY
  }
}

// Anthropic
client<llm> Anthropic_Opus4 {
  provider anthropic
  options {
    model "claude-opus-4-1-20250805"
    api_key env.ANTHROPIC_API_KEY
  }
}

client<llm> Anthropic_Sonnet4 {
  provider anthropic
  options {
    model "claude-sonnet-4-20250514"
    api_key env.ANTHROPIC_API_KEY
  }
}

client<llm> Anthropic_Haiku {
  provider anthropic
  retry_policy Constant
  options {
    model "claude-haiku-4-5-20251001"
    api_key env.ANTHROPIC_API_KEY
  }
}

// Ollama (local) — NOT included in default fallback pools.
// Unauthenticated plain-HTTP; use only in explicitly opt-in clients.
// Requires Ollama running locally: `ollama serve`
client<llm> Ollama_Default {
  provider openai-generic
  options {
    base_url "http://localhost:11434/v1"
    model "magistral:latest"
    default_role "user"
  }
}

// Local Ollama pool — single-entry fallback for consistent naming with cloud pools.
// Functions that should run locally reference OllamaLocal; no cloud fallback by design.
client<llm> OllamaLocal {
  provider fallback
  options {
    strategy [Ollama_Default]
  }
}

// ============================================================================
// LOGICAL CLIENTS — fallback pools used by BAML functions
// Functions reference these names; order defines preference + automatic failover
// ============================================================================

// "Big" model pool — for synthesis, architecture analysis, complex reasoning
client<llm> CustomGPT5 {
  provider fallback
  retry_policy Exponential
  options {
    strategy [OpenAI_GPT5, Anthropic_Sonnet4]
  }
}

// "Fast" model pool — for lightweight tasks, parsing, extraction
// retry_policy Exponential provides backoff on 429s from parallel council role execution
client<llm> CustomGPT5Mini {
  provider fallback
  retry_policy Exponential
  options {
    strategy [OpenAI_GPT5Mini, Anthropic_Haiku]
  }
}

// Direct aliases kept for any code that references these
client<llm> CustomOpus4 {
  provider fallback
  options {
    strategy [Anthropic_Opus4, OpenAI_GPT5]
  }
}

client<llm> CustomSonnet4 {
  provider fallback
  options {
    strategy [Anthropic_Sonnet4, OpenAI_GPT5]
  }
}

client<llm> CustomHaiku {
  provider fallback
  options {
    strategy [Anthropic_Haiku, OpenAI_GPT5Mini]
  }
}

// Round-robin for load distribution
client<llm> CustomFast {
  provider round-robin
  options {
    strategy [CustomGPT5Mini, CustomHaiku]
  }
}

// https://docs.boundaryml.com/docs/snippets/clients/retry
retry_policy Constant {
  max_retries 3
  strategy {
    type constant_delay
    delay_ms 200
  }
}

retry_policy Exponential {
  max_retries 2
  strategy {
    type exponential_backoff
    delay_ms 300
    multiplier 1.5
    max_delay_ms 10000
  }
}
