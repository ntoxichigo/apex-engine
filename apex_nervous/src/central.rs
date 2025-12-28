use apex_core::agent::Agent;
use crate::signals::SignalPriority;
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExecutiveCommand {
    pub id: Uuid,
    pub command_type: CommandType,
    pub target_agents: Vec<Uuid>,
    pub priority: SignalPriority,
    pub parameters: Vec<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum CommandType {
    Migrate { destination: (f64, f64) },
    FormGroup { group_id: Uuid },
    CoordinatedAttack { target: Uuid },
    ResourceShare { amount: f64 },
    EmergencyScatter,
    Synchronize { pattern: String },
}

pub struct CentralNervousSystem {
    command_queue: VecDeque<ExecutiveCommand>,
    active_strategies: Vec<Strategy>,
    global_state: GlobalState,
    decision_history: Vec<(u64, CommandType)>,
}

#[derive(Debug, Clone)]
pub struct Strategy {
    _name: String,
    priority: f64,
    conditions: Vec<Condition>,
    actions: Vec<CommandType>,
}

#[derive(Debug, Clone)]
enum Condition {
    PopulationAbove(usize),
    #[allow(dead_code)]
    PopulationBelow(usize),
    EnergyThreshold { average: f64 },
    #[allow(dead_code)]
    ThreatLevel { level: f64 },
    #[allow(dead_code)]
    TimeElapsed { steps: u64 },
}

#[derive(Debug, Clone)]
pub struct GlobalState {
    total_population: usize,
    average_energy: f64,
    threat_level: f64,
    current_step: u64,
}

impl CentralNervousSystem {
    pub fn new() -> Self {
        let strategies = vec![
            Strategy {
                _name: "Population Control".to_string(),
                priority: 0.8,
                conditions: vec![Condition::PopulationAbove(500)],
                actions: vec![CommandType::EmergencyScatter],
            },
            Strategy {
                _name: "Resource Crisis".to_string(),
                priority: 0.9,
                conditions: vec![Condition::EnergyThreshold { average: 20.0 }],
                actions: vec![CommandType::ResourceShare { amount: 10.0 }],
            },
            Strategy {
                _name: "Group Formation".to_string(),
                priority: 0.6,
                conditions: vec![
                    Condition::PopulationAbove(50),
                    Condition::EnergyThreshold { average: 50.0 },
                ],
                actions: vec![CommandType::FormGroup { group_id: Uuid::new_v4() }],
            },
        ];
        
        Self {
            command_queue: VecDeque::new(),
            active_strategies: strategies,
            global_state: GlobalState {
                total_population: 0,
                average_energy: 0.0,
                threat_level: 0.0,
                current_step: 0,
            },
            decision_history: Vec::new(),
        }
    }
    
    pub fn update_global_state(&mut self, agents: &[Agent], step: u64) {
        self.global_state.total_population = agents.len();
        self.global_state.average_energy = if !agents.is_empty() {
            agents.iter().map(|a| a.energy as f64).sum::<f64>() / agents.len() as f64
        } else {
            0.0
        };
        self.global_state.current_step = step;
    }
    
    pub fn set_threat_level(&mut self, level: f64) {
        self.global_state.threat_level = level;
    }
    
    pub fn process_strategic_decisions(&mut self, agents: &[Agent]) -> Vec<ExecutiveCommand> {
        let mut commands = Vec::new();
        
        // Evaluate strategies
        for strategy in &self.active_strategies {
            if self.evaluate_conditions(&strategy.conditions) {
                // Generate commands for this strategy
                for action in &strategy.actions {
                    let command = self.generate_command(action.clone(), agents, strategy.priority);
                    commands.push(command.clone());
                    self.command_queue.push_back(command);
                    self.decision_history.push((self.global_state.current_step, action.clone()));
                }
            }
        }
        
        // Limit history size
        if self.decision_history.len() > 10000 {
            self.decision_history.drain(0..1000);
        }
        
        commands
    }
    
    fn evaluate_conditions(&self, conditions: &[Condition]) -> bool {
        conditions.iter().all(|cond| match cond {
            Condition::PopulationAbove(threshold) => {
                self.global_state.total_population > *threshold
            },
            Condition::PopulationBelow(threshold) => {
                self.global_state.total_population < *threshold
            },
            Condition::EnergyThreshold { average } => {
                self.global_state.average_energy < *average
            },
            Condition::ThreatLevel { level } => {
                self.global_state.threat_level > *level
            },
            Condition::TimeElapsed { steps } => {
                self.global_state.current_step % steps == 0
            },
        })
    }
    
    fn generate_command(&self, command_type: CommandType, agents: &[Agent], priority: f64) -> ExecutiveCommand {
        let priority_level = if priority > 0.8 {
            SignalPriority::Critical
        } else if priority > 0.6 {
            SignalPriority::High
        } else if priority > 0.4 {
            SignalPriority::Medium
        } else {
            SignalPriority::Low
        };
        
        let target_agents = match &command_type {
            CommandType::EmergencyScatter => {
                // Target all agents
                agents.iter().map(|a| a.id).collect()
            },
            CommandType::ResourceShare { .. } => {
                // Target agents with high energy
                agents.iter()
                    .filter(|a| a.energy > 100.0)
                    .take(10)
                    .map(|a| a.id)
                    .collect()
            },
            CommandType::FormGroup { .. } => {
                // Target nearby agents
                agents.iter()
                    .take(20)
                    .map(|a| a.id)
                    .collect()
            },
            _ => vec![],
        };
        
        ExecutiveCommand {
            id: Uuid::new_v4(),
            command_type,
            target_agents,
            priority: priority_level,
            parameters: vec![],
        }
    }
    
    pub fn get_next_command(&mut self) -> Option<ExecutiveCommand> {
        self.command_queue.pop_front()
    }
    
    pub fn add_strategy(&mut self, strategy: Strategy) {
        self.active_strategies.push(strategy);
    }
    
    pub fn get_global_state(&self) -> &GlobalState {
        &self.global_state
    }
    
    pub fn get_decision_history(&self) -> &[(u64, CommandType)] {
        &self.decision_history
    }
}

impl Default for CentralNervousSystem {
    fn default() -> Self {
        Self::new()
    }
}
