package main

import (
	"fmt"
	"math/rand"
	"sync"
	"time"
)

/**
 * Sentient City OS - Raft Consensus Module (Simulation)
 * 
 * In a smart city, if the master traffic controller goes offline (e.g., power failure),
 * the remaining districts must immediately elect a new leader using the Raft Consensus Algorithm
 * to prevent catastrophic traffic accidents and power grid failures.
 */

type State int

const (
	Follower State = iota
	Candidate
	Leader
)

type DistrictNode struct {
	ID          int
	State       State
	CurrentTerm int
	VotedFor    int
	Votes       int
	mu          sync.Mutex
}

func NewDistrict(id int) *DistrictNode {
	return &DistrictNode{
		ID:          id,
		State:       Follower,
		CurrentTerm: 0,
		VotedFor:    -1,
	}
}

func (n *DistrictNode) startElection(nodes []*DistrictNode, wg *sync.WaitGroup) {
	defer wg.Done()

	n.mu.Lock()
	n.State = Candidate
	n.CurrentTerm++
	n.VotedFor = n.ID
	n.Votes = 1 // Votes for itself
	fmt.Printf("[Raft] District %d became CANDIDATE for Term %d\n", n.ID, n.CurrentTerm)
	n.mu.Unlock()

	// Simulate requesting votes from other districts via gRPC
	for _, peer := range nodes {
		if peer.ID != n.ID {
			peer.mu.Lock()
			if peer.CurrentTerm < n.CurrentTerm {
				peer.CurrentTerm = n.CurrentTerm
				peer.VotedFor = n.ID
				n.mu.Lock()
				n.Votes++
				n.mu.Unlock()
				fmt.Printf("  -> District %d granted vote to District %d\n", peer.ID, n.ID)
			}
			peer.mu.Unlock()
		}
	}

	n.mu.Lock()
	if n.Votes > len(nodes)/2 {
		n.State = Leader
		fmt.Printf("[Raft] >>> DISTRICT %d ELECTED AS NEW CITY LEADER (Term %d) <<<\n", n.ID, n.CurrentTerm)
		fmt.Printf("[Raft] District %d is now coordinating traffic lights and power grid.\n", n.ID)
	}
	n.mu.Unlock()
}

func main() {
	fmt.Println("====================================================")
	fmt.Println("  SENTIENT CITY OS - DISTRIBUTED CONSENSUS ENGINE")
	fmt.Println("  Raft Leader Election Simulator")
	fmt.Println("====================================================\n")

	// 5 City Districts
	nodes := []*DistrictNode{
		NewDistrict(1), NewDistrict(2), NewDistrict(3), NewDistrict(4), NewDistrict(5),
	}

	fmt.Println("[System] City operating normally. District 1 is Leader.")
	nodes[0].State = Leader
	time.Sleep(1 * time.Second)

	fmt.Println("\n[CRITICAL] District 1 experienced a catastrophic power failure! (Node Offline)")
	nodes[0].State = Follower // Simulated crash
	
	time.Sleep(1 * time.Second)
	fmt.Println("[System] Election Timeout reached. Followers triggering new election...")

	var wg sync.WaitGroup
	// District 3 initiates election first due to randomized timer
	wg.Add(1)
	go nodes[2].startElection(nodes, &wg)

	wg.Wait()
	fmt.Println("\n[System] City stabilized under new leader. Split-brain prevented.")
}
