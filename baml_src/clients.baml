// Physical providers own retries. Logical fallback pools do not retry so they can
// advance to the next provider without multiplying attempts.

client<llm> OpenAIFast {
  provider openai-responses
  retry_policy CloudRetry
  options {
    model "gpt-5-mini"
    api_key env.OPENAI_API_KEY
  }
}

client<llm> OpenAISmart {
  provider openai-responses
  retry_policy CloudRetry
  options {
    model "gpt-5.2"
    api_key env.OPENAI_API_KEY
  }
}

client<llm> OllamaFast {
  provider openai-generic
  retry_policy LocalRetry
  options {
    base_url "http://localhost:11434/v1"
    model "llama3.2:latest"
    default_role "user"
  }
}

client<llm> OllamaSmart {
  provider openai-generic
  retry_policy LocalRetry
  options {
    base_url "http://localhost:11434/v1"
    model "gpt-oss:latest"
    default_role "user"
  }
}

client<llm> Fast {
  provider fallback
  options {
    strategy [OpenAIFast, OllamaFast, OllamaSmart]
  }
}

client<llm> Smart {
  provider fallback
  options {
    strategy [OpenAISmart, OllamaSmart, OllamaFast]
  }
}

client<llm> PdfFast {
  provider fallback
  options {
    strategy [OpenAIFast]
  }
}

client<llm> PdfSmart {
  provider fallback
  options {
    strategy [OpenAISmart]
  }
}

retry_policy CloudRetry {
  max_retries 2
  strategy {
    type exponential_backoff
    delay_ms 300
    multiplier 1.5
    max_delay_ms 10000
  }
}

retry_policy LocalRetry {
  max_retries 1
  strategy {
    type constant_delay
    delay_ms 150
  }
}
