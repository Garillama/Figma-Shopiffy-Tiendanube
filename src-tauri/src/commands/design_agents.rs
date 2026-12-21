use tauri::State;

use crate::db::AppDatabase;
use crate::error::CommandErrorDto;
use crate::services::design_agents::{
    self, DesignAgentDto, DesignAgentRunDto, RunDesignOrchestrationInput,
};

#[tauri::command]
pub fn list_design_agents() -> Vec<DesignAgentDto> {
    design_agents::list_design_agents()
}

#[tauri::command(async)]
pub fn run_design_orchestration(
    db: State<'_, AppDatabase>,
    input: RunDesignOrchestrationInput,
) -> Result<DesignAgentRunDto, CommandErrorDto> {
    design_agents::run_design_orchestration(&db, input).map_err(CommandErrorDto::from)
}

#[tauri::command]
pub fn list_design_agent_runs(
    db: State<'_, AppDatabase>,
    project_id: String,
) -> Result<Vec<DesignAgentRunDto>, CommandErrorDto> {
    design_agents::list_design_agent_runs(&db, &project_id).map_err(CommandErrorDto::from)
}
