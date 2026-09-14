class MetaBamlFunction {
  name string
  description string
  parameters string[]
  returns string
}
class MetaBamlClass {
  name string
  description string
  parameters string[]
  returns string
}

class MetaBamlEnum {
  name string
  description string
  values string[]
}

class DynamicExtraction {
  @@dynamic
}

function ExtractDynamicData(text: string) -> DynamicExtraction {
  client Fast
  prompt #"
    Extract the information in the input using the runtime-provided schema.

    Input:
    ---
    {{ text }}
    ---

    {{ ctx.output_format }}
  "#
}

function GetMetaBamlFunctions(user_input: string) -> MetaBamlFunction[] {
  client Fast
  prompt #"
    Analyze this user input and provide meta baml functions that are needed to implement the user input:
    {{ user_input }}

    {{ ctx.output_format }}
  "#
}


function GetMetaBamlClasses(user_input: string) -> MetaBamlClass[] {
  client Fast
  prompt #"
    Analyze this user input and provide meta baml classes that are needed to implement the user input:
    {{ user_input }}

    {{ ctx.output_format }}
  "#
}

function GetMetaBamlEnums(user_input: string) -> MetaBamlEnum[] {
  client Fast
  prompt #"
    Analyze this user input and provide meta baml enums that are needed to implement the user input:
    {{ user_input }}

    {{ ctx.output_format }}
  "#
}

// ============================================================================
// COMPLEX TEST CASES - Real-world schema generation scenarios
// ============================================================================

// Test: E-commerce product catalog system
test meta_ecommerce_system {
  functions [GetMetaBamlFunctions, GetMetaBamlClasses, GetMetaBamlEnums]
  args {
    user_input #"
      Build an e-commerce product catalog system that can:
      1. Categorize products with hierarchical categories
      2. Track inventory levels and warehouse locations
      3. Handle product variants (size, color, material)
      4. Support dynamic pricing with discount rules
      5. Generate product recommendations based on user browsing history
      6. Validate product data before publishing
      7. Track product reviews and ratings
      8. Handle product bundles and kits
    "#
  }
}

// Test: Healthcare patient management system
test meta_healthcare_system {
  functions [GetMetaBamlFunctions, GetMetaBamlClasses, GetMetaBamlEnums]
  args {
    user_input #"
      Create a healthcare patient management system that handles:
      - Patient demographics and medical history
      - Appointment scheduling with multiple providers
      - Prescription management and drug interaction checks
      - Lab results and diagnostic reports
      - Insurance verification and billing
      - HIPAA-compliant audit logging
      - Emergency contact notifications
      - Treatment plan tracking and adherence monitoring
    "#
  }
}

// Test: Financial trading and portfolio management
test meta_financial_trading {
  functions [GetMetaBamlFunctions, GetMetaBamlClasses, GetMetaBamlEnums]
  args {
    user_input #"
      Develop a trading platform with:
      - Real-time market data analysis
      - Portfolio optimization with risk assessment
      - Automated trading strategies (momentum, mean reversion, arbitrage)
      - Multi-asset support (stocks, bonds, derivatives, crypto)
      - Compliance checks for regulatory requirements
      - Transaction cost analysis
      - Performance attribution and benchmarking
      - Tax loss harvesting recommendations
    "#
  }
}

// Test: Content moderation and classification
test meta_content_moderation {
  functions [GetMetaBamlFunctions, GetMetaBamlClasses, GetMetaBamlEnums]
  args {
    user_input #"
      Build a multi-modal content moderation system:
      - Classify text content for toxicity, spam, and policy violations
      - Detect sensitive content in images (violence, adult content, etc.)
      - Identify misinformation and fact-check claims
      - Support multi-language content analysis
      - Provide confidence scores and explanations
      - Allow human-in-the-loop review workflow
      - Track moderator decisions and appeal processes
      - Generate moderation reports and analytics
    "#
  }
}

// Test: Complex data extraction from documents
test meta_document_extraction {
  functions [GetMetaBamlFunctions, GetMetaBamlClasses, GetMetaBamlEnums]
  args {
    user_input #"
      Extract structured data from various document types:
      - Invoices: vendor info, line items, taxes, totals
      - Contracts: parties, terms, obligations, dates, signatures
      - Resumes: contact info, experience, education, skills
      - Medical records: diagnoses, medications, procedures, dates
      - Financial statements: balance sheet, income statement, cash flow
      Each extraction should include confidence scores and source references
    "#
  }
}

// Test: Multi-step conversational AI workflow
test meta_conversational_workflow {
  functions [GetMetaBamlFunctions, GetMetaBamlClasses, GetMetaBamlEnums]
  args {
    user_input #"
      Create a conversational AI assistant for customer support that:
      1. Classifies user intent from natural language queries
      2. Extracts entities (order numbers, product names, dates)
      3. Retrieves relevant knowledge base articles
      4. Generates personalized responses with tone matching
      5. Escalates to human agents when confidence is low
      6. Tracks conversation context across multiple turns
      7. Suggests follow-up actions (refunds, replacements, etc.)
      8. Measures customer satisfaction from conversation
    "#
  }
}

// Test: Code analysis and bug detection
test meta_code_analysis {
  functions [GetMetaBamlFunctions, GetMetaBamlClasses, GetMetaBamlEnums]
  args {
    user_input #"
      Build a code analysis system that:
      - Detects security vulnerabilities (SQL injection, XSS, etc.)
      - Identifies code smells and anti-patterns
      - Suggests refactoring opportunities
      - Analyzes code complexity and maintainability
      - Checks coding standards compliance
      - Detects potential performance issues
      - Identifies dead code and unused imports
      - Generates fix suggestions with code snippets
    "#
  }
}

// Test: Supply chain and logistics optimization
test meta_supply_chain {
  functions [GetMetaBamlFunctions, GetMetaBamlClasses, GetMetaBamlEnums]
  args {
    user_input #"
      Optimize supply chain operations:
      - Demand forecasting across multiple regions
      - Inventory optimization with safety stock calculations
      - Route planning for delivery optimization
      - Supplier performance evaluation
      - Risk assessment for supply disruptions
      - Carbon footprint calculation for shipments
      - Real-time shipment tracking and ETA predictions
      - Warehouse space allocation recommendations
    "#
  }
}

// Test: Legal document analysis
test meta_legal_analysis {
  functions [GetMetaBamlFunctions, GetMetaBamlClasses, GetMetaBamlEnums]
  args {
    user_input #"
      Analyze legal documents and contracts:
      - Identify key clauses (termination, liability, IP rights, etc.)
      - Extract parties, dates, and obligations
      - Detect potentially problematic terms
      - Compare against standard templates
      - Flag regulatory compliance issues
      - Identify missing or ambiguous clauses
      - Suggest revisions for clarity
      - Generate executive summaries of lengthy contracts
    "#
  }
}

// Test: Social media analytics and sentiment analysis
test meta_social_media_analytics {
  functions [GetMetaBamlFunctions, GetMetaBamlClasses, GetMetaBamlEnums]
  args {
    user_input #"
      Analyze social media data:
      - Multi-dimensional sentiment analysis (positive, negative, neutral, mixed)
      - Topic extraction and trending detection
      - Influencer identification and reach analysis
      - Brand mention tracking and competitor analysis
      - Crisis detection and alert generation
      - Demographic segmentation of audience
      - Engagement prediction for content types
      - Campaign effectiveness measurement
    "#
  }
}

// Test: Edge case - Minimal input
test meta_minimal_input {
  functions [GetMetaBamlFunctions, GetMetaBamlClasses, GetMetaBamlEnums]
  args {
    user_input "Summarize text"
  }
}

// Test: Edge case - Ambiguous requirements
test meta_ambiguous_input {
  functions [GetMetaBamlFunctions, GetMetaBamlClasses, GetMetaBamlEnums]
  args {
    user_input #"
      Make it better. The system should be faster and more accurate.
      Add some AI features that users will like.
    "#
  }
}

// Test: Edge case - Highly technical domain
test meta_technical_domain {
  functions [GetMetaBamlFunctions, GetMetaBamlClasses, GetMetaBamlEnums]
  args {
    user_input #"
      Build a quantum circuit optimization system:
      - Analyze quantum gate sequences for NISQ devices
      - Reduce circuit depth while preserving fidelity
      - Map logical qubits to physical topology
      - Optimize for specific error models
      - Estimate resource requirements (gates, qubits, time)
      - Suggest error mitigation strategies
    "#
  }
}

// Test: Multi-domain integration
test meta_multi_domain_integration {
  functions [GetMetaBamlFunctions, GetMetaBamlClasses, GetMetaBamlEnums]
  args {
    user_input #"
      Create an integrated platform combining:
      - CRM for customer relationship management
      - Marketing automation with campaign tracking
      - Sales pipeline with forecasting
      - Customer support ticketing
      - Analytics and reporting across all domains
      - Email and SMS communication
      - Payment processing and invoicing
      - Document storage and sharing
      All with unified user authentication and role-based access
    "#
  }
}

// Test: Real-time event processing
test meta_event_processing {
  functions [GetMetaBamlFunctions, GetMetaBamlClasses, GetMetaBamlEnums]
  args {
    user_input #"
      Process real-time event streams:
      - Fraud detection on financial transactions
      - Anomaly detection in system metrics
      - Pattern recognition in user behavior
      - Alert generation with severity classification
      - Event correlation across multiple sources
      - Predictive maintenance for equipment
      - Dynamic threshold adjustment based on context
    "#
  }
}

// Test: Complex nested data structures
test meta_nested_structures {
  functions [GetMetaBamlFunctions, GetMetaBamlClasses, GetMetaBamlEnums]
  args {
    user_input #"
      Model a university course registration system:
      - Universities have multiple colleges
      - Colleges have departments
      - Departments offer courses
      - Courses have prerequisites (other courses)
      - Courses have sections with schedules
      - Students have majors, minors, and academic history
      - Generate degree audit reports showing requirements
      - Detect scheduling conflicts
      - Recommend courses based on degree progress
    "#
  }
}

// Test: Runtime-defined extraction schema with nested classes and an aliased enum
test extract_dynamic_contact {
  functions [ExtractDynamicData]

  type_builder {
    enum PreferredContactMethod {
      EMAIL @alias("email address")
      PHONE @alias("phone number")
    }

    class DynamicContactInfo {
      email string? @description("The person's email address")
      phone string? @description("The person's phone number")
      preferred_method PreferredContactMethod @description("Preferred contact channel")
    }

    dynamic class DynamicExtraction {
      person_name string @description("The person's full name")
      contact DynamicContactInfo
    }
  }

  args {
    text "Taylor Morgan can be reached at taylor@example.com and prefers email."
  }
}
