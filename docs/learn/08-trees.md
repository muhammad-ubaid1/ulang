# Part 8 · Trees and search structures

[Course contents](../tutorial.md) · [Installation](../install.md) · [Handbook](../handbook.md)

A folder can hold several folders. A decision may have two possible outcomes. A priority queue usually needs only its smallest item. All three can use trees, but they need different ways to store the branches. Start with a picture, then follow one operation from the root. Lessons 33–35 build on [recursion](03-functions.md), [records](04-data.md) and [links](07-design.md). The heap, trie and AVL lessons are independent extensions.

In a rooted tree each node other than the root has one parent. A leaf has no children. The depth of a node counts edges from the root. The AVL program counts height in **nodes** along the longest downward path, so a leaf has height 1. See the [handbook comparison](../handbook.md#trees-and-search-structures) for representation choices and limits.

- [33 Walk a folder tree](#33-walk-a-folder-tree)
- [34 Traverse a binary tree in order](#34-traverse-a-binary-tree-in-order)
- [35 Build and query a binary search tree](#35-build-and-query-a-binary-search-tree)
- [36 Sort with a binary min heap](#36-sort-with-a-binary-min-heap)
- [37 Share prefixes with a trie](#37-share-prefixes-with-a-trie)
- [38 Rebalance an AVL search tree](#38-rebalance-an-avl-search-tree)

Run the commands from the repository root. The first command runs the example. The second runs the file's boundary checks and should print `ok test_edges`. To try optimized native execution, replace `interpret` with `run` and add `--release` before any argument separator. Make edits in a scratch copy.

## 33 Walk a folder tree

Visit a parent before all of its children and count the folders.

```text
root
├── notes
├── photos
│   └── trip
└── music
```

[Open 33_tree.ulg](../../examples/learn/33_tree.ulg)

```ulg
struct Folder {
    name: String,
    children: List<Folder>
}

fn leaf(name: String) -> Folder {
    return Folder { name: name, children: [] }
}

fn preorder(folder: Folder) -> List<String> {
    var names = [folder.name]
    for child in folder.children {
        for name in preorder(child) { names.push(name) }
    }
    return names
}

fn test_edges() {
    assert(leaf("empty").children.is_empty())
    let group = Folder { name: "root", children: [leaf("x"), leaf("y")] }
    assert(preorder(group) == ["root", "x", "y"])
}

fn main() {
    let photos = Folder { name: "photos", children: [leaf("trip")] }
    let root = Folder { name: "root", children: [leaf("notes"), photos, leaf("music")] }
    let names = preorder(root)
    for name in names { print(name) }
    print(names.len())
}
```

**Run the example**

```text
ulang interpret examples/learn/33_tree.ulg
ulang test examples/learn/33_tree.ulg
```

**Expected output from the program**

```output
root
notes
photos
trip
music
5
```

### Trace the result

Start at the bottom of `main`. The value `photos` holds one child. The root has three children. Every call to `preorder` starts its own list with the current folder's name. A leaf returns that one name because its loop has no iterations. This is the base case even though there is no explicit `if`.

| Call returning | Names handed to the parent |
|---|---|
| notes | notes |
| trip | trip |
| photos | photos, trip |
| music | music |
| root | root, notes, photos, trip, music |

This is a depth-first walk. The call on photos finishes its whole subtree before music. The final 5 counts the root too. Because the program builds values in memory, it never reads actual directories. Repeatedly building lists of names makes the return values easy to inspect, at the cost of copying them.

**Try it.** Add `leaf("archive")` after trip inside photos. Predict the two lines immediately before the count.

<details>
<summary>Check your answer</summary>

Archive appears before music. The final three lines are `archive`, `music` and `6`. A second folder named trip would also be counted. Different folders can share a label.

</details>

---

## 34 Traverse a binary tree in order

Use optional links to keep left and right positions distinct.

```text
       4         row 0
      / \
     2   6       rows 1 and 2
        /
       5         row 3
```

[Open 34_binary_tree.ulg](../../examples/learn/34_binary_tree.ulg)

```ulg
struct Node {
    value: Int,
    left: Option<Int>,
    right: Option<Int>
}

fn inorder(nodes: List<Node>, link: Option<Int>) -> List<Int> {
    var values: List<Int> = []
    match link {
        None => return values,
        Some(i) => {
            let node = nodes[i]
            values = inorder(nodes, node.left)
            values.push(node.value)
            for n in inorder(nodes, node.right) {
                values.push(n)
            }
        },
    }
    return values
}

fn test_edges() {
    assert(inorder([], None).is_empty())
    let root = Node { value: 9, left: None, right: Some(1) }
    let child = Node { value: 1, left: None, right: None }
    assert(inorder([root, child], Some(0)) == [9, 1])
}

fn main() {
    let nodes = [
    Node { value: 4, left: Some(1), right: Some(2) },
    Node { value: 2, left: None, right: None },
    Node { value: 6, left: Some(3), right: None },
    Node { value: 5, left: None, right: None }
    ]
    for n in inorder(nodes, Some(0)) { print(n) }
}
```

**Run the example**

```text
ulang interpret examples/learn/34_binary_tree.ulg
ulang test examples/learn/34_binary_tree.ulg
```

**Expected output from the program**

```output
2
4
5
6
```

### Trace the result

The root has value 4 but lives at index 0. Its right link `Some(2)` leads to row 2, whose value is 6. A missing child is `None`. That case returns an empty list. The other case first collects everything on the left, then the node value, then everything on the right.

1. Visiting 4 suspends work on 4 while the left side produces 2.
2. Append 4. The partial result is now 2, 4.
3. Visiting 6 first produces 5 from its left child, then 6 itself.

This example is sorted because its keys satisfy the search-tree rule. The test deliberately constructs a different binary tree with 1 to the right of 9. Inorder for that tree is 9, 1. The function assumes valid, acyclic links. A link back to an ancestor would keep creating calls.

**Try it.** Exchange the root's left and right links without changing any row numbers. What sequence is printed?

<details>
<summary>Check your answer</summary>

The old right side now runs first. Expect 5, 6, 4, 2. To get preorder instead, start the result with the current value and append the results of both recursive calls in order.

</details>

---

## 35 Build and query a binary search tree

Insert unsorted keys, ignore duplicates and answer membership queries.

```text
        8
       / \
      3   10
     / \
    1   6
```

[Open 35_search_tree.ulg](../../examples/learn/35_search_tree.ulg)

```ulg
struct Node {
    key: Int,
    left: Int,
    right: Int
}

// The root is row 0. A link of -1 means no child.
fn build(keys: List<Int>) -> List<Node> {
    var nodes: List<Node> = []
    for key in keys {
        let next = nodes.len()
        var i = 0
        while i < next {
            if key == nodes[i].key { break }
            if key < nodes[i].key {
                if nodes[i].left == -1 { nodes[i].left = next }
                i = nodes[i].left
            } else {
                if nodes[i].right == -1 { nodes[i].right = next }
                i = nodes[i].right
            }
        }
        if i == next {
            nodes.push(Node { key: key, left: -1, right: -1 })
        }
    }
    return nodes
}

fn contains(nodes: List<Node>, target: Int) -> Bool {
    if nodes.is_empty() { return false }
    var i = 0
    while i != -1 {
        let node = nodes[i]
        if target == node.key { return true }
        if target < node.key { i = node.left } else { i = node.right }
    }
    return false
}

fn test_edges() {
    assert(!contains(build([]), 0))
    let tree = build([-1, 0, 1, 1])
    assert(tree.len() == 3)
    assert(contains(tree, -1) && contains(tree, 1))
    assert(!contains(tree, 2))
}

fn main() {
    let tree = build([8, 3, 10, 1, 6, 3])
    print(tree.len())
    print(contains(tree, 6))
    print(contains(tree, 7))
}
```

**Run the example**

```text
ulang interpret examples/learn/35_search_tree.ulg
ulang test examples/learn/35_search_tree.ulg
```

**Expected output from the program**

```output
5
true
false
```

### Trace the result

The list stores nodes in insertion order. A link stores a row number. `-1` means a missing **link**, so the key −1 remains valid. A new node is about to occupy row `next`. On finding a vacant child, the builder writes that future row number and moves there. This ends the loop and appends the node. When a key is already present the loop stops at an existing index and nothing is appended.

| Key | Decisions | Result |
|---|---|---|
| 3 again | left from 8, equal at 3 | five distinct keys remain |
| 6 | left from 8, right from 3 | found |
| 7 | left from 8, right from 3, right from 6 | missing link |

Every key to the left must be smaller and every key to the right larger, including deeper descendants. A search visits only one path. Sorted insertion can turn this path into a long chain. Lesson 38 addresses that case.

**Try it.** Build the tree from `[1, 2, 3, 4, 5]`. How many nodes will a search for 5 inspect?

<details>
<summary>Check your answer</summary>

All five. Every new key went to the right. With insertion order `[3, 2, 4, 1, 5]` the same search visits 3, 4 and 5.

</details>

---

## 36 Sort with a binary min heap

Keep the smallest item at the root and remove items in priority order.

```text
Array after all insertions      [1, 2, 8, 5, 2]
Indices                           0  1  2  3  4

              1
             / \
            2   8
           / \
          5   2
```

[Open 36_min_heap.ulg](../../examples/learn/36_min_heap.ulg)

```ulg
// Insert at the end, then move smaller values toward the root.
fn heap_sort(items: List<Int>) -> List<Int> {
    var heap: List<Int> = []
    for item in items {
        heap.push(item)
        var i = heap.len() - 1
        while i > 0 {
            let parent = (i - 1) / 2
            if heap[parent] <= item { break }
            heap[i] = heap[parent]
            i = parent
        }
        heap[i] = item
    }

    var output: List<Int> = []
    while !heap.is_empty() {
        output.push(heap[0])
        let last = heap.pop().unwrap_or(0)
        if heap.is_empty() { break }
        var i = 0
        while 2 * i + 1 < heap.len() {
            var child = 2 * i + 1
            let right = child + 1
            if right < heap.len() && heap[right] < heap[child] {
                child = right
            }
            if last <= heap[child] { break }
            heap[i] = heap[child]
            i = child
        }
        heap[i] = last
    }
    return output
}

fn test_edges() {
    assert(heap_sort([]).is_empty())
    assert(heap_sort([7]) == [7])
    assert(heap_sort([2, -1, 3, 0, -1, 1]) == [-1, -1, 0, 1, 2, 3])
}

fn main() {
    for n in heap_sort([5, 2, 8, 1, 2]) { print(n) }
}
```

**Run the example**

```text
ulang interpret examples/learn/36_min_heap.ulg
ulang test examples/learn/36_min_heap.ulg
```

**Expected output from the program**

```output
1
2
2
5
8
```

### Trace the result

A heap fills each level from left to right. That makes positions sufficient for finding relatives. At index i the left child is `2 * i + 1` and the right is one further on. The parent of a non-root node is `(i - 1) / 2` using integer division. Each parent must be at most as large as either child. Siblings can be in either order.

During insertion, treat the new slot as a hole. If its parent is too large, move that parent down and continue from its old position. Inserting 1 into `[2, 5, 8]` moves 5 and 2 down, leaving `[1, 2, 8, 5]`.

During removal, save the root in the output. Take the final element out and find its new place by promoting the smaller child until the element fits. With a single item, popping it empties the heap. The immediate break avoids writing index 0 of an empty list. The two 2s both reach the output.

**Try it.** Predict the result for `[4, -2, 4, 0]`. Why would walking the underlying list once be insufficient?

<details>
<summary>Check your answer</summary>

The removals give −2, 0, 4, 4. The heap invariant only orders parents relative to children. For example, the diagram stores 8 before 5. Each removal restores the invariant before asking for the next minimum.

</details>

---

## 37 Share prefixes with a trie

Store words one Unicode scalar at a time and distinguish words from prefixes.

```text
root
├── t ── e ── a*       * ends a stored word
│   │    └── n*
│   └── o*
└── π*
```

[Open 37_trie.ulg](../../examples/learn/37_trie.ulg)

```ulg
struct Node {
    next: Map<String, Int>,
    word: Bool
}

fn empty_node() -> Node {
    return Node { next: Map<String, Int>(), word: false }
}

fn build(words: List<String>) -> List<Node> {
    var nodes = [empty_node()]
    for word in words {
        var i = 0
        for letter in word {
            match nodes[i].next.get(letter) {
                Some(child) => i = child,
                None => {
                    let child = nodes.len()
                    nodes[i].next.insert(letter, child)
                    nodes.push(empty_node())
                    i = child
                },
            }
        }
        nodes[i].word = true
    }
    return nodes
}

fn contains(nodes: List<Node>, query: String) -> Bool {
    var i = 0
    for letter in query {
        match nodes[i].next.get(letter) {
            Some(child) => i = child,
            None => return false,
        }
    }
    return nodes[i].word
}

fn test_edges() {
    let trie = build(["", "π", "π", "πx"])
    assert(trie.len() == 3)
    assert(contains(trie, "") && contains(trie, "π"))
    assert(!contains(trie, "Π"))
}

fn main() {
    let trie = build(["tea", "ten", "to", "π"])
    var queries = args()
    if queries.is_empty() { queries = ["ten", "te", "π", "toast"] }
    for query in queries { print(contains(trie, query)) }
}
```

**Run the example**

```text
ulang interpret examples/learn/37_trie.ulg
ulang test examples/learn/37_trie.ulg
```

**Expected output from the program**

```output
true
false
true
false
```

### Trace the result

Each row is a node. Its map connects a one-scalar string to another row. The root is always row 0. While inserting ten after tea, the first two lookups succeed. Only the final n needs a new node. Setting `word` marks the end without blocking longer words.

Ten reaches a marked node, te reaches an unmarked one, π reaches a marked one and toast fails when a has no outgoing edge from the node for to. Only the exact spelling counts. The root itself can mark an empty word. The test also checks that inserting π twice creates no extra nodes.

Try your own queries from the repository root.

```sh
ulang run examples/learn/37_trie.ulg -- tea to te
```

Expect true, true and false. An empty argument list selects the demonstration queries. ULang compares the exact scalar sequence and does no case folding or normalization.

**Try it.** Add `"te"` to the dictionary. Will either tea or ten disappear? How many new nodes are needed?

<details>
<summary>Check your answer</summary>

Both longer words stay. No node is added because the path already exists. The existing node for te gains an end marker, so the second default answer becomes true.

</details>

---

## 38 Rebalance an AVL search tree

Repair a search tree after insertion while keeping its keys in order.

```text
Insert 30, 10, 20     Rotate left at 10     Rotate right at 30
        30                    30                    20
       /                     /                     /  \
     10                    20                    10    30
       \                   /
        20               10
```

[Open 38_avl.ulg](../../examples/learn/38_avl.ulg)

```ulg
// Each subtree is [] or [one root]. Height counts nodes.
struct Node {
    key: Int,
    height: Int,
    left: List<Node>,
    right: List<Node>
}

fn height(tree: List<Node>) -> Int {
    if tree.is_empty() { return 0 }
    return tree[0].height
}

fn make(key: Int, left: List<Node>, right: List<Node>) -> Node {
    var h = height(left)
    if height(right) > h { h = height(right) }
    return Node { key: key, height: h + 1, left: left, right: right }
}

fn rotate_right(root: Node) -> Node {
    let pivot = root.left[0]
    let lower = make(root.key, pivot.right, root.right)
    return make(pivot.key, pivot.left, [lower])
}

fn rotate_left(root: Node) -> Node {
    let pivot = root.right[0]
    let lower = make(root.key, root.left, pivot.left)
    return make(pivot.key, [lower], pivot.right)
}

fn balance(root: Node) -> Node {
    let gap = height(root.left) - height(root.right)
    if gap > 1 {
        let child = root.left[0]
        if height(child.right) > height(child.left) {
            return rotate_right(make(root.key, [rotate_left(child)], root.right))
        }
        return rotate_right(root)
    }
    if gap < -1 {
        let child = root.right[0]
        if height(child.left) > height(child.right) {
            return rotate_left(make(root.key, root.left, [rotate_right(child)]))
        }
        return rotate_left(root)
    }
    return root
}

fn insert(tree: List<Node>, key: Int) -> List<Node> {
    if tree.is_empty() { return [make(key, [], [])] }
    let root = tree[0]
    if key == root.key { return tree }
    if key < root.key {
        let left = insert(root.left, key)
        return [balance(make(root.key, left, root.right))]
    }
    let right = insert(root.right, key)
    return [balance(make(root.key, root.left, right))]
}

fn build(keys: List<Int>) -> List<Node> {
    var tree: List<Node> = []
    for key in keys { tree = insert(tree, key) }
    return tree
}

fn inorder(tree: List<Node>) {
    if tree.is_empty() { return }
    inorder(tree[0].left)
    print(tree[0].key)
    inorder(tree[0].right)
}

fn test_edges() {
    assert(height(build([])) == 0)
    let expected = make(2, [make(1, [], [])], [make(3, [], [])])
    for keys in [[3, 2, 1], [1, 2, 3], [3, 1, 2], [1, 3, 2]] {
        assert(build(keys) == [expected])
    }
    let larger = build([1, 2, 3, 4, 5, 6, 7, 4])
    assert(height(larger) == 3 && larger[0].key == 4)
    assert(larger[0].left[0].right[0].key == 3)
}

fn main() {
    let tree = build([30, 10, 20])
    print(tree[0].key)
    print(height(tree))
    inorder(tree)
}
```

**Run the example**

```text
ulang interpret examples/learn/38_avl.ulg
ulang test examples/learn/38_avl.ulg
```

**Expected output from the program**

```output
20
2
10
20
30
```

### Trace the result

AVL trees add a second rule to binary search order. The heights of the two subtrees at every node must differ by at most one. Here an empty subtree is `[]` and a nonempty subtree is a list containing one root. The helpers maintain this convention. It provides the indirection required by recursive records. Never put two roots in one of these lists.

Read the functions in this order.

1. `height` returns 0 for an empty list. `make` computes the new node's height from both children. A leaf has height 1.
2. `insert` chooses a side by key. It returns a new tree, so `build` must save the returned value. Equal keys leave the tree unchanged.
3. `balance` measures left height minus right height. At 30 the difference is +2. The left child leans right, so the code first rotates that child left and then rotates 30 right.
4. A rotation moves a middle subtree between the old and new roots. Rebuilding the lower node first keeps the cached heights correct. The new root is 20, the height is 2 and the inorder walk still gives 10, 20, 30.

| Heavy path | Insert these keys | Repair at the unbalanced node |
|---|---|---|
| left, left | 3, 2, 1 | rotate right |
| right, right | 1, 2, 3 | rotate left |
| left, right | 3, 1, 2 | rotate the left child left, then the node right |
| right, left | 1, 3, 2 | rotate the right child right, then the node left |

The test compares the entire resulting tree for all four inputs. This is an insertion example. It omits deletion. Copies of nested values can dominate the cost even though the comparison path stays short.

**Try it.** Replace the keys with `[1, 2, 3, 4, 5, 6, 7, 4]`. Predict the first two lines and the number of keys printed after them.

<details>
<summary>Check your answer</summary>

The root is 4 and the height is 3. Seven distinct keys follow in ascending order. The final duplicate leaves the tree unchanged.

</details>

---

Previous · [Enums, generics, linked lists and tests](07-design.md)

Next · [Graphs and paths](09-graphs.md)
