## General structure
Our project is structed into these components:
### Graph
The data structure for storing the nodes and edges of the graph as well as methods for efficiently accessing this data.
### Query 
The component that is responsible for executing the queries.
### Parsing
This module contains the two components responsible for reading input and writing the query outputs.
### Search
This module contains our search engine that actually executes the searches. This module also contains the component that capsulates the logic for processing variable length patterns.
### Helpers
Various utility functions for searching.

## External Libraries
We are using the HashMap and HashSet implementations FxHashMap and FxHashSet from the rustc-hash library.