//! CLI command implementations for Project Chonost
//!
//! This module contains all command handlers for the CLI.

use crate::output::{print_banner, print_section, print_subsection};
use anyhow::Result;
use chonost_core::{
    architecture::Architecture, modules::ModuleDefinition, principles::AIPrinciple,
    ProjectChonost, UserPersona,
};
use chonost_competitor::{comparison::FeatureComparison, competitors::CompetitorCatalog};

/// Display executive summary
pub fn summary() -> Result<()> {
    print_banner();
    println!();

    let project = ProjectChonost::new();
    let summary_text = project.summary();

    print_section("Executive Summary");
    println!("{}", summary_text);

    Ok(())
}

/// Show technical architecture overview
pub fn architecture() -> Result<()> {
    print_banner();
    println!();

    print_section("Technical Architecture");

    let arch = Architecture::default();
    println!("{}", arch.summary());

    print_subsection("Monorepo Structure");
    println!(
        r#"
The Chonost project follows a monorepo structure with the following components:

- **Backend**: FastAPI (Python)
- **Frontend**: React (TypeScript)
- **Database**: PostgreSQL
- **Container**: Docker (complete environment)
- **Vector DB**: Qdrant (for semantic search)
- **AI Orchestration**: Router AI (intelligent model selection)
"#
    );

    print_subsection("Key Design Decisions");
    println!(
        r#"
1. **Modular & Extensible Core**
   - Small, focused core with extension modules
   - Stable core, flexible features

2. **Provider Agnosticism**
   - No vendor lock-in
   - Easy to switch between AI providers
   - Support for cloud and local models

3. **Configuration Flexibility**
   - Hybrid configuration (UI + .json/.yaml files)
   - User preference support
"#
    );

    Ok(())
}

/// Detail the three core modules
pub fn modules() -> Result<()> {
    print_banner();
    println!();

    print_section("Core Modules");

    let module_definitions = ModuleDefinition::all();

    for module in &module_definitions {
        println!("{}", module.summary());
    }

    print_subsection("Module Interactions");
    println!(
        r#"
The three core modules work together to provide a comprehensive AI development environment:

1. **The All-Seeing Eye** monitors and understands the project context
2. **The Forge** executes code safely based on that context
3. **The Living Dictionary** provides knowledge and documentation

This creates a feedback loop where context → execution → knowledge → better context
"#
    );

    print_subsection("Safety Mechanisms");
    println!(
        r#"
All modules implement safety first:

- User approval required for significant actions
- Transparent execution with planning display
- Emergency stop button available
- Audit trail for all operations
"#
    );

    Ok(())
}

/// Explain user personas and use cases
pub fn personas() -> Result<()> {
    print_banner();
    println!();

    print_section("User Personas");

    let personas = UserPersona::all();

    for persona in &personas {
        print_subsection(&format!("{} Persona", persona.display_name()));
        println!("{}", persona.description());
        println!();
    }

    print_subsection("Use Cases");
    println!(
        r#"
### The Novelist Use Cases:
- Creative writing with AI assistance
- Plot development and character arcs
- Long-form story management
- Interactive fiction creation

### The Researcher Use Cases:
- Large dataset analysis
- Research paper synthesis
- Citation management
- Knowledge graph building

### The World-Builder Use Cases:
- Interactive world mapping
- Timeline and history management
- Complex relationship visualization
- Cross-referencing and consistency checking
"#
    );

    Ok(())
}

/// List AI principles and design philosophy
pub fn principles() -> Result<()> {
    print_banner();
    println!();

    print_section("AI Principles (The Constitution)");

    let principles = AIPrinciple::all();

    for principle in &principles {
        print_subsection(&principle.name);
        println!("{}", principle.definition);
        println!();
        println!("Key Implementations:");
        for impl_item in &principle.implementations {
            println!("  • {}", impl_item);
        }
        println!();
    }

    print_subsection("Design Philosophy");
    println!(
        r#"
The Chonost AI Constitution is built on these core beliefs:

1. **User Agency**: Humans remain in control at all times
2. **Transparency**: AI operations are visible and understandable
3. **Accessibility**: Easy to start, powerful to master
4. **Independence**: No vendor lock-in, flexibility for the future

These principles guide every design decision and implementation choice.
"#
    );

    print_subsection("The Principal-Agent Problem");
    println!(
        r#"
Chonost addresses the fundamental challenge of AI as an agent:

**Problem**: How do we ensure AI (the agent) always acts in the user's (the principal's) best interest?

**Solution**: The Transparent Agency principle
- AI must declare intent (action plan) before execution
- User must approve before any significant action
- Live, traceable execution keeps user informed

This transforms AI from an autonomous actor to a co-pilot that requires explicit permission.
"#
    );

    Ok(())
}

/// Show competitor landscape analysis
pub fn competitors() -> Result<()> {
    print_banner();
    println!();

    print_section("Competitor Analysis");

    let catalog = CompetitorCatalog::new();
    println!("{}", catalog.summary());

    println!();
    print_subsection("Market Analysis");
    println!("{}", catalog.market_analysis());

    println!();
    print_subsection("Feature Comparison");
    println!("{}", FeatureComparison::markdown_table());

    Ok(())
}

/// Generate complete Project Chonost summary report
pub fn all() -> Result<()> {
    print_banner();
    println!();
    println!("{}", "=".repeat(60));
    println!(" PROJECT CHONOST - COMPLETE SUMMARY REPORT ");
    println!("{}", "=".repeat(60));
    println!();

    // Executive Summary
    summary()?;
    println!("\n{}", "-".repeat(60));

    // Architecture
    architecture()?;
    println!("\n{}", "-".repeat(60));

    // Modules
    modules()?;
    println!("\n{}", "-".repeat(60));

    // Personas
    personas()?;
    println!("\n{}", "-".repeat(60));

    // Principles
    principles()?;
    println!("\n{}", "-".repeat(60));

    // Competitors
    competitors()?;
    println!("\n{}", "=".repeat(60));

    println!();
    println!("End of Project Chonost Summary Report");
    println!();

    Ok(())
}

/// Export data as JSON
pub fn export(output_path: Option<&str>) -> Result<()> {
    use serde_json;

    let project = ProjectChonost::new();
    let catalog = CompetitorCatalog::new();

    let export_data = serde_json::json!({
        "project": {
            "name": project.name,
            "description": project.description,
            "architecture": project.architecture,
            "modules": project.modules,
            "personas": project.personas,
            "principles": project.principles,
        },
        "competitors": catalog.all(),
        "feature_comparison": FeatureComparison::all(),
    });

    let json = serde_json::to_string_pretty(&export_data)?;

    if let Some(path) = output_path {
        std::fs::write(path, &json)?;
        println!("Exported to: {}", path);
    } else {
        println!("{}", json);
    }

    Ok(())
}