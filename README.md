## External Libraries

Wir verwenden die HashMap- bzw. HashSet-Implementierungen FxHashMap und FxHashSet aus der rustc-hash Library.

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

