// Consolidates grounded question answering from langchainx, toolz, and cod.
enum CitationKind {
  DOCUMENT @alias("document")
  CODE @alias("code")
  LOG @alias("log")
  URL @alias("URL")
  OTHER @alias("other")
  @@dynamic
}

class GroundedCitation {
  kind CitationKind @stream.done @stream.not_null
  source string @description("Source label, path, or URL from the supplied context")
  excerpt string @description("Short supporting excerpt copied from the context")
  @@dynamic
}

class GroundedAnswer {
  answer string @stream.with_state
  supported_by_context bool
  citations (GroundedCitation @stream.done)[]
  @@dynamic
}

function CondenseFollowUpQuestion(chat_history: string, question: string) -> string {
  client Fast
  prompt #"
    Rewrite the follow-up question as a standalone question in its original language.
    Preserve intent and do not answer it.

    Chat history:
    {{ chat_history }}

    Follow-up question:
    {{ question }}

    Return only the standalone question.
  "#
}

function AnswerFromDocuments(context: string, question: string) -> GroundedAnswer {
  client Fast
  prompt #"
    Answer only from the supplied context. If the context is insufficient, say that the
    answer is unknown, set supported_by_context to false, and do not invent citations.

    Context:
    ---
    {{ context }}
    ---

    Question:
    {{ question }}

    {{ ctx.output_format }}
  "#
}

test extension_condense_follow_up_question_ollama {
  functions [CondenseFollowUpQuestion]
  args {
    chat_history "User asked how BAML dynamic enums work. Assistant explained TypeBuilder."
    question "Can I add aliases to them?"
  }
  @@assert( {{ this|length > 0 }} )
}

test extension_answer_from_documents_ollama {
  functions [AnswerFromDocuments]
  args {
    context #"
      [docs/type-builder] Dynamic enums can receive values at runtime through TypeBuilder.
      [docs/aliases] Enum values may use @alias to expose model-facing labels.
    "#
    question "Can a dynamic enum value have a model-facing alias?"
  }
  @@assert( {{ this.supported_by_context }} )
}
