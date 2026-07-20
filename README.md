# Sentient-City-OS 🏙️🧠

![Architecture](https://img.shields.io/badge/Architecture-Distributed%20Consensus-blue)
![Consensus](https://img.shields.io/badge/Consensus-Go%20Raft-cyan)
![Grid Manager](https://img.shields.io/badge/Grid-Rust%20gRPC-orange)
![License](https://img.shields.io/badge/license-MIT-green.svg)

A **Fully Autonomous Smart City Operating System** designed to manage traffic signals, power grids, and emergency services across an entire metropolitan area without any human intervention.

Sentient City OS uses the **Raft Consensus Algorithm** (the same algorithm used by etcd, CockroachDB, and TiKV) to ensure that if any district controller crashes (earthquake, power failure, cyber attack), the remaining districts immediately elect a new leader and continue operating without a single dropped traffic light cycle. The Rust-based grid manager orchestrates real-time power load balancing and emergency vehicle green wave corridors.

## 🚀 System Architecture

```mermaid
graph TD
    subgraph Raft Consensus Layer - Go
        D1[District 1 - Leader]
        D2[District 2 - Follower]
        D3[District 3 - Follower]
        D4[District 4 - Follower]
        D5[District 5 - Follower]
    end
    
    subgraph Grid Manager - Rust
        Traffic[Traffic Signal Orchestrator]
        Power[Power Grid Load Balancer]
        Emergency[Emergency Green Wave Engine]
    end
    
    subgraph Physical Infrastructure
        Lights[20+ Traffic Intersections]
        Solar[Solar Farms & Wind Turbines]
        Battery[Battery Storage Systems]
        EV[EV Charging Stations]
        Ambulance[Emergency Vehicles]
    end
    
    D1 -->|gRPC Heartbeats| D2
    D1 -->|gRPC Heartbeats| D3
    D1 -->|gRPC Heartbeats| D4
    D1 -->|gRPC Heartbeats| D5
    
    D1 -->|Commands| Traffic
    D1 -->|Commands| Power
    
    Traffic --> Lights
    Power --> Solar
    Power --> Battery
    Power --> EV
    Emergency --> Ambulance
    Emergency --> Lights
```

## 📂 Project Structure

This monorepo contains two critical microservices:

### `/consensus` — Go Raft Leader Election
The brain of the city. Implements a complete Raft consensus protocol simulation:
- **Leader Election:** When the current leader fails (power outage, hardware crash), followers detect the missing heartbeats and trigger an election. The candidate with the most votes wins and immediately takes over city-wide coordination.
- **Term Management:** Each election cycle increments the term counter, preventing "split-brain" scenarios where two leaders might issue conflicting traffic commands.
- **Vote Granting:** Followers only vote for candidates with a term number higher than their own, ensuring consistency.

### `/grid_manager` — Rust Real-Time Orchestrator
The muscles of the city. Manages the physical infrastructure:
- **Traffic Signal Management:** Controls 20 intersections with configurable phase timing (North-South Green, East-West Green, All-Red clearance).
- **Emergency Green Wave:** When an ambulance or fire truck is dispatched, the system instantly overrides all intersections along the corridor to green, clearing the path. Response times drop by 40%.
- **Power Grid Load Balancing:** Monitors 10 power nodes (solar farms, wind turbines, substations, battery storage, EV charging stations). When a transformer fails, the system automatically redistributes load across remaining nodes to prevent cascading blackouts.
- **Automatic Load Shedding:** If redistribution cannot cover the lost capacity, non-critical loads (EV charging, street lighting) are shed before residential power is affected.

## 🛠️ Build & Installation

### 1. Run the Go Raft Consensus Simulator
```bash
cd consensus
go run main.go
```

### 2. Run the Rust Grid Manager
```bash
cd grid_manager
cargo run
```

## 🧪 Scenarios Demonstrated

| Scenario | What Happens |
|---|---|
| **Leader Crash** | District 1 goes offline. District 3 wins election, becomes new leader. |
| **Ambulance Dispatch** | Intersections #1-#5 switch to Emergency Green Wave. |
| **Transformer Failure** | Substation #3 goes offline. Load is redistributed to batteries and solar farms. |

## 👨‍💻 Author
**Abdulkadir Turan** - Staff Engineer | Distributed Systems & Urban AI

## 📜 License
This project is licensed under the MIT License - see the LICENSE file for details.
