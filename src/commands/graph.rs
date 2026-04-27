use crate::graph;
use crate::storage::Storage;
use anyhow::Result;

pub fn export(storage: impl Storage) -> Result<()> {
    let graph = graph::export::export(&storage)?;
    println!("Control room graph exported");
    println!("  Health: {:?}", graph.overall_health);
    println!("  Packs:  {}", graph.pack_count);
    println!("  Nodes:  {}", graph.nodes.len());
    println!("  Edges:  {}", graph.edges.len());
    println!("  JSON:   {}", graph::export::GRAPH_JSON_PATH);
    println!("  MD:     {}", graph::export::GRAPH_MD_PATH);
    println!("  Tasks:  {}", graph::export::BUILD_SURFACES_JSON_PATH);
    Ok(())
}

pub fn tasks(storage: impl Storage) -> Result<()> {
    let graph = graph::export::export(&storage)?;
    println!("Control room build surfaces");
    println!("  Count: {}", graph.recommendations.len());
    println!("  JSON:  {}", graph::export::BUILD_SURFACES_JSON_PATH);
    for rec in graph.recommendations.iter().take(12) {
        println!(
            "  - P{} [{:?}] {} -> {}",
            rec.priority, rec.state, rec.title, rec.owner_agent
        );
        println!("    Proof: {}", rec.required_proof);
        println!("    Command: {}", rec.command);
    }
    Ok(())
}

pub fn serve(storage: impl Storage, port: u16) -> Result<()> {
    graph::serve::serve(&storage, port)
}
