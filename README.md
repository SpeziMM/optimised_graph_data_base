## General structure
Our project is structed into these components:
### Graph
The data structure for storing the nodes and edges of the graph as well as methods for efficiently accessing the data.
### Query 
The component that is responsible for executing the queries.
### Parsing
This module contains the two components responsible for reading input/writing the query outputs.
### Search
This module contains our search engine that actually executes the searches. This module also contains the component that capsulates the logic for processing variable length patterns.

## Optimizations

- We are using improved HashSets as Rust has pretty inefficient standard implementations
- We are pausing our variable search when we find a certain amount of nodes that match the variable length edge pattern and resume our standard search with these nodes.
Then if these nodes did not result in matches or if we want to find all pairs, we return to the variable length part to find other matches. This improves our performance if we are simply looking for one match.
## External Libraries

We are using the HashMap and the HashSet Implementations FxHashMap and FxHashSet aus der rustc-hash library.

## Test Script

Run a simple test:

```
python3 caller.py tests/example.in
``` 

Run all tests:

```
python3 caller.py tests/*.in
```

Flags:
```
-h, --help            show this help message and exit
-v, --verbose
-n, --no-outfile      Run without expected output, print output instead
-g GRAPH, --graph GRAPH
                Use a separate file with the input graph data (only read queries from the .in file)
--execute EXECUTE     Specifies how to call the child process which is tested/benchmarked
--timeout TIMEOUT     Time limit for each file in seconds (0 = unlimited). Terminates with an error if the timeout is
                reached
-j, --json            Provide JSON output with detailed stats
-t, --timings         Print overall timings
```

## Git Initialization

```sh
git clone git@gitlab.kit.edu:kit/itec/os/release/effcpp_final_2025.git <dir>
cd <dir>
git remote add own git@gitlab.kit.edu:kit/iti/ae/teaching/2025/final/<groupname>
git push -u own main
```

