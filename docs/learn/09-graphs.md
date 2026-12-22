# Part 9 · Graphs and paths

[Course contents](../tutorial.md) · [Installation](../install.md) · [Handbook](../handbook.md)

A graph describes connections. A vertex might be a town, a course or a device. An edge can mean a road, a dependency or a cable. Decide what each edge means before choosing the algorithm. You can start here after [the stack and queue lessons](05-structures.md).

Throughout this chapter a graph with n vertices uses IDs 0 through n − 1. In an adjacency list, row u lists the vertices reachable in one step from u. An empty row still represents a vertex. For undirected edges, list both directions. The examples use small fixed inputs so you can trace the steps by hand. See the [handbook comparison](../handbook.md#graphs-and-paths) before adapting them to external data.

- [39 Find connected components with DFS](#39-find-connected-components-with-dfs)
- [40 Measure directed distances with BFS](#40-measure-directed-distances-with-bfs)
- [41 Order a DAG and detect cycles](#41-order-a-dag-and-detect-cycles)
- [42 Test whether a graph is bipartite](#42-test-whether-a-graph-is-bipartite)
- [43 Find weighted shortest paths with Dijkstra](#43-find-weighted-shortest-paths-with-dijkstra)
- [44 Connect a network with a minimum spanning tree](#44-connect-a-network-with-a-minimum-spanning-tree)

Run the commands from the repository root. The first command runs the example. The second runs the file's boundary checks and should print `ok test_edges`. To try optimized native execution, replace `interpret` with `run` and add `--release` before any argument separator. Make edits in a scratch copy.

## 39 Find connected components with DFS

Count the vertices in each connected part of an undirected graph.

```text
0 ─── 1       3 ─── 4       5
 \   /
   2
```

[Open 39_components.ulg](../../examples/learn/39_components.ulg)

```ulg
// Undirected edges must be listed at both ends.
fn sizes(edges: List<List<Int>>) -> List<Int> {
    var seen = Set<Int>()
    var counts: List<Int> = []
    for start in 0..edges.len() {
        if seen.contains(start) { continue }
        var stack = [start]
        var size = 0
        while !stack.is_empty() {
            let u = stack.pop().unwrap_or(-1)
            if seen.insert(u) {
                size = size + 1
                for v in edges[u] {
                    if !seen.contains(v) { stack.push(v) }
                }
            }
        }
        counts.push(size)
    }
    return counts
}

fn test_edges() {
    assert(sizes([]).is_empty())
    assert(sizes([[], []]) == [1, 1])
    assert(sizes([[0, 1, 1], [0, 0]]) == [2])
}

fn main() {
    let edges: List<List<Int>> = [[1, 2], [0, 2], [0, 1], [4], [3], []]
    for count in sizes(edges) { print(count) }
}
```

**Run the example**

```text
ulang interpret examples/learn/39_components.ulg
ulang test examples/learn/39_components.ulg
```

**Expected output from the program**

```output
3
2
1
```

### Trace the result

Start from the lowest numbered vertex that has not been visited. The stack holds vertices still to examine. Removing the last one gives depth-first search (DFS). Each successful `seen.insert(u)` marks a new vertex and adds one to this component. A vertex may be pushed several times before its first visit. Only the first pop counts it.

| Start | What happens | Size |
|---|---|---|
| 0 | Push 1 then 2. Pop 2 and discover another route to 1. A repeated pop of 1 is ignored. | 3 |
| 3 | Visit 3 and 4. Neither reaches the triangle. | 2 |
| 5 | Its row is empty, so the stack empties immediately. | 1 |

The outer loop skips the already seen starts 1, 2 and 4. The size of an isolated vertex is one. The test covers an empty graph, two isolated vertices, a self-loop and repeated edges. The inputs here must have in-range neighbors and symmetric rows. For untrusted input, check these conditions before calling `sizes`.

**Try it.** Join vertices 2 and 3 in both rows. What does the program print? What sum should stay the same?

<details>
<summary>Check your answer</summary>

The first walk now reaches 0 through 4. The sizes are 5 and 1. Their sum remains 6 because every vertex is counted once.

</details>

---

## 40 Measure directed distances with BFS

Find the fewest edges from one starting point, even with a cycle.

```text
0 → 1 → 3 → 4     5
0 → 2 → 3
2 → 0

Repeated numbers refer to the same vertex.
```

[Open 40_bfs.ulg](../../examples/learn/40_bfs.ulg)

```ulg
// -1 means unreachable. Reject invalid vertices before traversal.
fn hops(edges: List<List<Int>>, start: Int) -> Result<List<Int>, String> {
    let n = edges.len()
    if start < 0 || start >= n { return Err("invalid start") }
    var distance: List<Int> = []
    for row in edges {
        for v in row {
            if v < 0 || v >= n { return Err("invalid edge") }
        }
        distance.push(-1)
    }
    distance[start] = 0
    var queue = [start]
    var head = 0
    while head < queue.len() {
        let u = queue[head]
        head = head + 1
        for v in edges[u] {
            if distance[v] == -1 {
                distance[v] = distance[u] + 1
                queue.push(v)
            }
        }
    }
    return Ok(distance)
}

fn test_edges() {
    let bad_start: Result<List<Int>, String> = Err("invalid start")
    assert(hops([], 0) == bad_start)
    let bad_edge: Result<List<Int>, String> = Err("invalid edge")
    assert(hops([[], [-1]], 0) == bad_edge)
    let reverse: Result<List<Int>, String> = Ok([-1, 0])
    assert(hops([[1], []], 1) == reverse)
    let loop: Result<List<Int>, String> = Ok([0])
    assert(hops([[0]], 0) == loop)
}

fn main() {
    let edges: List<List<Int>> = [[1, 2], [3], [0, 3], [4], [], []]
    match hops(edges, 0) {
        Ok(distances) => {
            for d in distances { print(d) }
        },
        Err(reason) => print(reason),
    }
}
```

**Run the example**

```text
ulang interpret examples/learn/40_bfs.ulg
ulang test examples/learn/40_bfs.ulg
```

**Expected output from the program**

```output
0
1
1
2
3
-1
```

### Trace the result

All edges count as one step. Breadth-first search (BFS) processes a queue from the front. Set a neighbor's distance as soon as you add it to the queue. That way the route back to 0 and the second route to 3 cannot enqueue either vertex twice.

| Vertex just processed | Waiting in the queue | Distances for vertices 0 through 5 |
|---|---|---|
| none | 0 | 0, −1, −1, −1, −1, −1 |
| 0 | 1, 2 | 0, 1, 1, −1, −1, −1 |
| 1 | 2, 3 | 0, 1, 1, 2, −1, −1 |
| 2 | 3 | 0, 1, 1, 2, −1, −1 |
| 3 | 4 | 0, 1, 1, 2, 3, −1 |
| 4 | empty | 0, 1, 1, 2, 3, −1 |

The earliest discovery is shortest because the queue processes each distance layer before the next one. The −1 for vertex 5 is a valid answer. A malformed vertex ID instead returns an error. Notice that validation checks every row, including rows the start cannot reach. The test uses explicit Result types so both the success and error types are known.

**Try it.** Use vertex 4 as the start. Then add the directed edge 4 → 0. Which vertices become reachable?

<details>
<summary>Check your answer</summary>

Initially only vertex 4 has distance 0. With the new edge the distances are 1, 2, 2, 3, 0, −1. Vertex 5 remains unreachable.

</details>

---

## 41 Order a DAG and detect cycles

Schedule tasks only after all their prerequisites have finished.

```text
        1 compile
       ↗         ↘
0 read             3 package
       ↘         ↗
        2 check

Second input      0 → 1 → 0
```

[Open 41_dag.ulg](../../examples/learn/41_dag.ulg)

```ulg
// Each edge goes from a prerequisite to a dependent task.
fn order(edges: List<List<Int>>) -> Result<List<Int>, String> {
    let n = edges.len()
    var incoming: List<Int> = []
    for i in 0..n { incoming.push(0) }
    for row in edges {
        for v in row {
            if v < 0 || v >= n { return Err("invalid edge") }
            incoming[v] = incoming[v] + 1
        }
    }
    var ready: List<Int> = []
    for i in 0..n {
        if incoming[i] == 0 { ready.push(i) }
    }
    var head = 0
    while head < ready.len() {
        let u = ready[head]
        head = head + 1
        for v in edges[u] {
            incoming[v] = incoming[v] - 1
            if incoming[v] == 0 { ready.push(v) }
        }
    }
    if ready.len() != n { return Err("cycle") }
    return Ok(ready)
}

fn test_edges() {
    let empty: Result<List<Int>, String> = Ok([])
    assert(order([]) == empty)
    let self_loop: Result<List<Int>, String> = Err("cycle")
    assert(order([[0]]) == self_loop)
    let partial: Result<List<Int>, String> = Err("cycle")
    assert(order([[], [2], [1]]) == partial)
    let bad_edge: Result<List<Int>, String> = Err("invalid edge")
    assert(order([[3]]) == bad_edge)
    let join: Result<List<Int>, String> = Ok([0, 1, 2])
    assert(order([[2], [2], []]) == join)
}

fn show(edges: List<List<Int>>) {
    match order(edges) {
        Ok(tasks) => {
            for task in tasks { print(task) }
        },
        Err(reason) => print(reason),
    }
}

fn main() {
    show([[1, 2], [3], [3], []])
    show([[1], [0]])
}
```

**Run the example**

```text
ulang interpret examples/learn/41_dag.ulg
ulang test examples/learn/41_dag.ulg
```

**Expected output from the program**

```output
0
1
2
3
cycle
```

### Trace the result

A directed acyclic graph (DAG) admits an order in which the source of every edge comes before its destination. Kahn's algorithm counts unfinished prerequisites in `incoming`. A zero count makes a task ready. The list `ready` doubles as the queue and the eventual answer. Its prefix before `head` contains completed tasks.

1. Initial counts are 0, 1, 1, 2. Start with task 0.
2. Completing 0 makes 1 and 2 ready. The order of the outgoing row breaks the tie.
3. Completing 1 leaves one prerequisite for 3. Completing 2 makes 3 ready.
4. All four tasks entered the queue. Return the order.

In the second graph neither task can start. The queue empties before all tasks have entered it, so `order` returns `Err("cycle")`. A cycle can block other tasks that are not themselves in the cycle. The algorithm reports its presence without identifying which edges form it.

**Try it.** Reverse the first row to `[2, 1]`. Then add an edge from 3 back to 1. Predict the first result after each change.

<details>
<summary>Check your answer</summary>

The reversed row gives 0, 2, 1, 3, also a valid order. The added edge makes 1 and 3 depend on each other. The first result is now cycle, even though 0 and 2 could finish.

</details>

---

## 42 Test whether a graph is bipartite

Divide vertices into two groups so that each edge crosses groups.

```text
Square                  Triangle
0 ─── 1                    0
│     │                   / \
3 ─── 2                  1 ─ 2
```

[Open 42_bipartite.ulg](../../examples/learn/42_bipartite.ulg)

```ulg
// Use symmetric adjacency lists for an undirected graph.
fn two_color(edges: List<List<Int>>) -> Bool {
    var color: List<Int> = []
    for row in edges { color.push(-1) }
    for start in 0..edges.len() {
        if color[start] != -1 { continue }
        color[start] = 0
        var queue = [start]
        var head = 0
        while head < queue.len() {
            let u = queue[head]
            head = head + 1
            for v in edges[u] {
                if color[v] == -1 {
                    color[v] = 1 - color[u]
                    queue.push(v)
                } else if color[v] == color[u] {
                    return false
                }
            }
        }
    }
    return true
}

fn test_edges() {
    assert(two_color([]))
    assert(two_color([[], [2], [1]]))
    assert(!two_color([[0]]))
    assert(!two_color([[], [2, 3], [1, 3], [1, 2]]))
}

fn main() {
    print(two_color([[1, 3], [0, 2], [1, 3], [0, 2]]))
    print(two_color([[1, 2], [0, 2], [0, 1]]))
}
```

**Run the example**

```text
ulang interpret examples/learn/42_bipartite.ulg
ulang test examples/learn/42_bipartite.ulg
```

**Expected output from the program**

```output
true
false
```

### Trace the result

Imagine a list of pairs of people who must sit at different tables. Assign one table to the first person, then the opposite table to each neighbor. The expression `1 - color[u]` flips 0 and 1. A color of −1 means that the person has not been assigned yet.

In the square, color 0 belongs to vertices 0 and 2. Vertices 1 and 3 share color 1. Every edge crosses groups. In the triangle, 1 and 2 both receive color 1 from 0. The edge between them violates the rule. This is the smallest simple odd cycle.

An undirected graph admits such a coloring exactly when it has no odd cycle. A single self-loop also fails. The outer loop starts a new coloring in each disconnected component. The function expects valid undirected input and returns only the decision. To display the groups, return the color list on success using an Option.

**Try it.** Add a diagonal connecting vertices 0 and 2 in the square. Remember to change both rows. Can it still be colored with two colors?

<details>
<summary>Check your answer</summary>

No. The diagonal closes the triangle 0, 1, 2. Those vertices would need three different colors.

</details>

---

## 43 Find weighted shortest paths with Dijkstra

Compare routes by total cost when an extra hop can be cheaper.

```text
From    To     Cost
  0      1       8
  0      2       1
  2      1       2
  2      3       7
  1      3       1
  4      —       isolated
```

[Open 43_dijkstra.ulg](../../examples/learn/43_dijkstra.ulg)

```ulg
// Each edge is (destination, cost). Distances of -1 mean unreachable.
fn distances(edges: List<List<(Int, Int)>>, start: Int) -> Result<List<Int>, String> {
    let n = edges.len()
    if start < 0 || start >= n { return Err("invalid start") }
    var best: List<Int> = []
    var done: List<Bool> = []
    for row in edges {
        for edge in row {
            if edge.0 < 0 || edge.0 >= n { return Err("invalid edge") }
            if edge.1 < 0 { return Err("negative cost") }
        }
        best.push(-1)
        done.push(false)
    }
    best[start] = 0
    for step in 0..n {
        var u = -1
        for i in 0..n {
            if done[i] || best[i] == -1 { continue }
            if u == -1 || best[i] < best[u] { u = i }
        }
        if u == -1 { break }
        done[u] = true
        for edge in edges[u] {
            let v = edge.0
            if done[v] { continue }
            if edge.1 > 9223372036854775807 - best[u] {
                return Err("distance overflow")
            }
            let candidate = best[u] + edge.1
            if best[v] == -1 || candidate < best[v] {
                best[v] = candidate
            }
        }
    }
    return Ok(best)
}

fn test_edges() {
    let negative: Result<List<Int>, String> = Err("negative cost")
    assert(distances([[(0, -1)]], 0) == negative)
    let zero: Result<List<Int>, String> = Ok([0, 0])
    assert(distances([[(1, 2), (1, 0)], [(0, 1)]], 0) == zero)
    let overflow: Result<List<Int>, String> = Err("distance overflow")
    assert(distances([[(1, 9223372036854775807)], [(2, 1)], []], 0) == overflow)
}

fn main() {
    let edges: List<List<(Int, Int)>> = [
    [(1, 8), (2, 1)],
    [(3, 1)],
    [(1, 2), (3, 7)],
    [],
    []
    ]
    match distances(edges, 0) {
        Ok(costs) => {
            for cost in costs { print(cost) }
        },
        Err(reason) => print(reason),
    }
}
```

**Run the example**

```text
ulang interpret examples/learn/43_dijkstra.ulg
ulang test examples/learn/43_dijkstra.ulg
```

**Expected output from the program**

```output
0
3
1
4
-1
```

### Trace the result

An edge is a tuple. Field `.0` is the destination and `.1` is the nonnegative weight. The list `best` records the cheapest known distance from the start. A value of −1 means that no route has been discovered. Pick the unfinished, reachable vertex with the smallest distance. The short-circuit expression `u == -1 || best[i] < best[u]` avoids indexing the initial sentinel.

| Vertex finalized | Improvement | best |
|---|---|---|
| 0 | Direct edges cost 8 and 1 | 0, 8, 1, −1, −1 |
| 2 | The route to 1 via 2 costs only 3. A path to 3 costs 8. | 0, 3, 1, 8, −1 |
| 1 | Going through 1 lowers the cost of 3 to 4. | 0, 3, 1, 4, −1 |
| 3 | No outgoing edges | 0, 3, 1, 4, −1 |

Once a vertex is finalized, a route through a more expensive unfinished vertex cannot improve it using nonnegative edges. That is why the program rejects negative costs. Zero is allowed. If evaluating a candidate to an unfinished vertex would overflow Int, this implementation reports an error immediately. It returns distances only. To recover a route, store a predecessor whenever a distance improves.

**Try it.** Make the direct edge 0 → 1 cost 2. Does the cheapest route to 3 still pass through 2?

<details>
<summary>Check your answer</summary>

No. The direct path to 1 now costs 2. Taking 1 → 3 brings the total to 3. The output becomes 0, 2, 1, 3, −1.

</details>

---

## 44 Connect a network with a minimum spanning tree

Choose a minimum-cost set of cables that connects every site.

```text
Undirected costs           Chosen edges
    0 ──8── 1              0 ──1── 2 ──2── 1 ──1── 3
    │     / │
    1   2   1
    │ /     │
    2 ──7── 3
```

[Open 44_spanning_tree.ulg](../../examples/learn/44_spanning_tree.ulg)

```ulg
struct Tree {
    parent: List<Int>,
    cost: Int
}

// Use -1 for a missing edge. The diagonal is ignored.
fn prim(matrix: List<List<Int>>) -> Result<Tree, String> {
    let n = matrix.len()
    if n == 0 { return Err("empty graph") }
    var parent: List<Int> = []
    var best: List<Int> = []
    var used: List<Bool> = []
    for row in matrix {
        if row.len() != n { return Err("not square") }
        parent.push(-1)
        best.push(-1)
        used.push(false)
    }
    for i in 0..n {
        for j in 0..i {
            if matrix[i][j] != matrix[j][i] { return Err("asymmetric") }
            if matrix[i][j] < -1 { return Err("invalid cost") }
        }
    }
    var total = 0
    best[0] = 0
    for step in 0..n {
        var u = -1
        for i in 0..n {
            if used[i] || best[i] == -1 { continue }
            if u == -1 || best[i] < best[u] { u = i }
        }
        if u == -1 { return Err("disconnected") }
        if best[u] > 9223372036854775807 - total { return Err("cost overflow") }
        total = total + best[u]
        used[u] = true
        for v in 0..n {
            let weight = matrix[u][v]
            if used[v] || weight == -1 { continue }
            if best[v] == -1 || weight < best[v] {
                best[v] = weight
                parent[v] = u
            }
        }
    }
    return Ok(Tree { parent: parent, cost: total })
}

fn test_edges() {
    let pair: Result<Tree, String> = Ok(Tree { parent: [-1, 0], cost: 0 })
    assert(prim([[0, 0], [0, 0]]) == pair)
    let bad: Result<Tree, String> = Err("asymmetric")
    assert(prim([[0, 1], [2, 0]]) == bad)
    let short: Result<Tree, String> = Err("not square")
    assert(prim([[0], [2, 0]]) == short)
    let expected: Result<Tree, String> = Ok(Tree { parent: [-1, 2, 0, 1], cost: 4 })
    assert(prim(network()) == expected)
}

fn network() -> List<List<Int>> {
    return [
    [0, 8, 1, -1],
    [8, 0, 2, 1],
    [1, 2, 0, 7],
    [-1, 1, 7, 0]
    ]
}

fn show(matrix: List<List<Int>>) {
    match prim(matrix) {
        Ok(tree) => print(tree.cost),
        Err(reason) => print(reason),
    }
}

fn main() {
    show(network())
    show([[0, -1], [-1, 0]])
}
```

**Run the example**

```text
ulang interpret examples/learn/44_spanning_tree.ulg
ulang test examples/learn/44_spanning_tree.ulg
```

**Expected output from the program**

```output
4
disconnected
```

### Trace the result

A matrix stores the cost from row u to column v. Here −1 means no cable is available. Zero is a valid cost. The program checks every row length before reading the opposite half of the matrix, then checks symmetry and the cost encoding. A diagonal entry cannot connect two different sites and is ignored.

Prim's algorithm starts at 0. For each site outside the tree, `best[v]` holds the cheapest **single cable** from the tree to v. `parent[v]` remembers its endpoint inside the tree. Only an unused vertex can join, so no chosen edge closes a cycle.

| Site added | Cable paid for | Total | What changes |
|---|---|---|---|
| 0 | none | 0 | Sites 1 and 2 have offers 8 and 1. |
| 2 | 0–2 | 1 | Site 1 improves to 2 and site 3 gets 7. |
| 1 | 2–1 | 3 | Site 3 improves to 1. |
| 3 | 1–3 | 4 | All sites are connected. |

The result contains the parent list `[-1, 2, 0, 1]` and total cost 4. The root has no parent. To recover the actual cables, pair each index after 0 with its parent. The test checks that whole structure. The second call supplies two isolated vertices. With no crossing cable the function reports disconnected instead of presenting a partial tree.

The number 4 also appeared in lesson 43. There it was the cost to reach one destination. Here it buys an entire network. The [handbook counterexample](../handbook.md#shortest-routes-or-cheapest-network) shows why those goals can lead to different trees.

**Try it.** Change both entries for edge 0–1 from 8 to 0. Which cables are selected? What happens if you change just one entry?

<details>
<summary>Check your answer</summary>

The free cable 0–1 comes first, then 0–2 and 1–3, for total cost 2. Changing just one direction returns asymmetric. Update the test expectation too if you change the shared network fixture.

</details>

---

Previous · [Trees and search structures](08-trees.md)

Next · [Build the basket calculator](../tutorial.md#build-a-shopping-list-calculator)
