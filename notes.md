# MS1: Exploration, Architecture & Research Plan
Problem 3: Distributed Unique ID Generator
## Initial problem
The initial task is to develop a system capable of generating IDs, either individually or in batches. Furthermore, the system must guarantee that each generated ID is unique and that IDs can be sorted chronologically.
## state-of-the-art exploration
Preliminary research has shown that the current state-of-the-art ID generations systems are based originally developed by Twitter (now X) `Snowflake ID` algorithm.
Each ID is structured the following way: 
1. Sign Bit (1 bit): always 0 to ensure positive numbers
2. Timestamp (41 bits): instead of using the Unix epoch time (start in 1970), which with 41 bits would end in 2038, it chooses its own starting time eg (2026-01-01) ending up in 2095. 
3. Worker Id (10 bits): sometimes split up in datacenter ID and machine ID, can later be used to determine which node generated the ID. 
4. Sequence number (12 bits): for each millisecond you have 2^12 = 4096 different IDs per machine

## system architecture

The system consists of multiple independent ID generator instances, each assigned a unique worker identifier through a distributed coordination mechanism. Incoming requests are distributed across the available instances by a load balancer, enabling scalability and fault tolerance. The system supports both individual and batch ID generation through a unified API. By maintaining the sequence number locally, each instance can generate identifiers without requiring inter-node communication during the generation process, thereby minimizing latency and coordination overhead. Clock synchronization mechanisms are employed to preserve uniqueness and approximate chronological ordering. Although the architecture ensures global uniqueness under correct worker allocation and timestamp management, it does not guarantee strict chronological ordering across distributed instances.
## interface contracts
The system exposes a REST-based API that enables clients to request identifiers either individually or in batches. Each successful request returns a 64-bit identifiers respecting the requirments.

Batch requests specify the desired number of identifiers, up to a predefined upper limit to prevent resource exhaustion. 

The interface ensures consistent behaviour across distributed instances. Standard HTTP status codes are used to communicate invalid requests, temporary service unavailability and internal failures.

Requests may be rejected if the system cannot safely guarantee identifier uniqueness, thereby prioritizing correctness over availability in critical failure scenarios.
## state model
## availability/resilience goals

## A concrete research plan comparing two approaches (with room to iterate as findings emerge).