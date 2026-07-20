use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::time::Instant;

/// Represents the state of a single traffic intersection
#[derive(Debug, Clone, Serialize, Deserialize)]
struct Intersection {
    id: u32,
    name: String,
    current_phase: TrafficPhase,
    queue_north_south: u32, // Number of vehicles waiting
    queue_east_west: u32,
    is_emergency_override: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
enum TrafficPhase {
    NorthSouthGreen,
    EastWestGreen,
    AllRed, // Safety clearance between phases
    EmergencyGreenWave, // All lights green for ambulance/fire truck corridor
}

/// Represents a power grid node (transformer, substation, solar farm)
#[derive(Debug, Clone, Serialize, Deserialize)]
struct PowerNode {
    id: u32,
    node_type: PowerNodeType,
    current_load_kw: f64,
    max_capacity_kw: f64,
    voltage: f64,
    is_online: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
enum PowerNodeType {
    SolarFarm,
    WindTurbine,
    Substation,
    BatteryStorage,
    EVChargingStation,
}

/// The main city grid manager that coordinates traffic and power in real-time
struct CityGridManager {
    intersections: HashMap<u32, Intersection>,
    power_nodes: HashMap<u32, PowerNode>,
}

impl CityGridManager {
    fn new() -> Self {
        let mut intersections = HashMap::new();
        let mut power_nodes = HashMap::new();

        // Initialize 20 intersections
        let street_names = vec![
            "Main St & 1st Ave", "Main St & 2nd Ave", "Broadway & 3rd Ave",
            "Oak Dr & 4th Ave", "Elm St & 5th Ave", "Park Blvd & 6th Ave",
            "Cedar Ln & 7th Ave", "Maple Rd & 8th Ave", "Pine St & 9th Ave",
            "Birch Ave & 10th St", "Walnut St & 11th Ave", "Cherry Ln & 12th Ave",
            "Spruce Dr & 13th Ave", "Ash St & 14th Ave", "Willow Way & 15th Ave",
            "Cypress Ct & 16th Ave", "Juniper St & 17th Ave", "Laurel Rd & 18th Ave",
            "Magnolia Blvd & 19th Ave", "Redwood Dr & 20th Ave",
        ];

        for (i, name) in street_names.iter().enumerate() {
            let id = (i + 1) as u32;
            intersections.insert(id, Intersection {
                id,
                name: name.to_string(),
                current_phase: TrafficPhase::NorthSouthGreen,
                queue_north_south: 0,
                queue_east_west: 0,
                is_emergency_override: false,
            });
        }

        // Initialize 10 power grid nodes
        let power_configs: Vec<(PowerNodeType, f64)> = vec![
            (PowerNodeType::SolarFarm, 5000.0),
            (PowerNodeType::WindTurbine, 3000.0),
            (PowerNodeType::Substation, 50000.0),
            (PowerNodeType::BatteryStorage, 10000.0),
            (PowerNodeType::EVChargingStation, 2000.0),
            (PowerNodeType::SolarFarm, 8000.0),
            (PowerNodeType::Substation, 50000.0),
            (PowerNodeType::WindTurbine, 4000.0),
            (PowerNodeType::BatteryStorage, 15000.0),
            (PowerNodeType::EVChargingStation, 3000.0),
        ];

        for (i, (node_type, capacity)) in power_configs.into_iter().enumerate() {
            let id = (i + 1) as u32;
            power_nodes.insert(id, PowerNode {
                id,
                node_type,
                current_load_kw: capacity * 0.6, // 60% initial load
                max_capacity_kw: capacity,
                voltage: 240.0,
                is_online: true,
            });
        }

        CityGridManager { intersections, power_nodes }
    }

    /// Trigger emergency green wave: clears a corridor of intersections for ambulance
    fn trigger_emergency_green_wave(&mut self, corridor: &[u32]) {
        println!("\n[EMERGENCY] 🚨 Ambulance dispatched! Clearing green wave corridor...");
        for &intersection_id in corridor {
            if let Some(intersection) = self.intersections.get_mut(&intersection_id) {
                intersection.current_phase = TrafficPhase::EmergencyGreenWave;
                intersection.is_emergency_override = true;
                println!(
                    "  [Traffic] Intersection #{} ({}) -> EMERGENCY GREEN WAVE",
                    intersection.id, intersection.name
                );
            }
        }
        println!("[EMERGENCY] Corridor cleared. Ambulance ETA: 3 minutes.\n");
    }

    /// Simulate a power grid cascading failure and automatic load shedding
    fn simulate_grid_failure(&mut self, failed_node_id: u32) {
        println!("[POWER GRID] ⚡ Transformer #{} OFFLINE! Initiating automatic load shedding...", failed_node_id);

        if let Some(node) = self.power_nodes.get_mut(&failed_node_id) {
            let lost_capacity = node.current_load_kw;
            node.is_online = false;
            node.current_load_kw = 0.0;

            println!("  [Grid] Lost {} kW of capacity. Redistributing load...", lost_capacity);

            // Redistribute to battery storage nodes
            let mut redistributed = 0.0;
            for (_, power_node) in self.power_nodes.iter_mut() {
                if power_node.is_online {
                    let available = power_node.max_capacity_kw - power_node.current_load_kw;
                    if available > 0.0 {
                        let transfer = available.min(lost_capacity - redistributed);
                        power_node.current_load_kw += transfer;
                        redistributed += transfer;
                        println!(
                            "  [Grid] Transferred {:.0} kW to {:?} #{}. Load: {:.0}/{:.0} kW",
                            transfer, power_node.node_type, power_node.id,
                            power_node.current_load_kw, power_node.max_capacity_kw
                        );
                        if redistributed >= lost_capacity {
                            break;
                        }
                    }
                }
            }

            if redistributed >= lost_capacity {
                println!("[POWER GRID] ✅ Load fully redistributed. Blackout PREVENTED.");
            } else {
                println!(
                    "[POWER GRID] ⚠️ Could only redistribute {:.0}/{:.0} kW. Shedding non-critical loads.",
                    redistributed, lost_capacity
                );
            }
        }
    }

    /// Print city-wide system status
    fn print_status(&self) {
        println!("\n========= SENTIENT CITY STATUS =========");
        
        let total_intersections = self.intersections.len();
        let emergency_count = self.intersections.values().filter(|i| i.is_emergency_override).count();
        println!("[Traffic] {} intersections managed. {} in emergency override.", total_intersections, emergency_count);

        let online_nodes = self.power_nodes.values().filter(|p| p.is_online).count();
        let total_load: f64 = self.power_nodes.values().map(|p| p.current_load_kw).sum();
        let total_capacity: f64 = self.power_nodes.values().filter(|p| p.is_online).map(|p| p.max_capacity_kw).sum();
        println!(
            "[Power]   {}/{} nodes online. Grid utilization: {:.1}%",
            online_nodes, self.power_nodes.len(),
            (total_load / total_capacity) * 100.0
        );
        println!("========================================\n");
    }
}

fn main() {
    println!("====================================================");
    println!("  SENTIENT CITY OS - GRID MANAGER (Rust)");
    println!("  Real-Time Traffic & Power Grid Orchestrator");
    println!("====================================================\n");

    let start = Instant::now();

    let mut city = CityGridManager::new();
    city.print_status();

    // Scenario 1: Ambulance emergency
    city.trigger_emergency_green_wave(&[1, 2, 3, 4, 5]);
    city.print_status();

    // Scenario 2: Power grid transformer failure
    city.simulate_grid_failure(3); // Substation #3 goes offline
    city.print_status();

    let elapsed = start.elapsed();
    println!("[System] City OS cycle completed in {:?}.", elapsed);
    println!("[System] Awaiting next heartbeat from Raft Consensus Leader...");
}
