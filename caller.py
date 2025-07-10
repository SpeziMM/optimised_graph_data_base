#!/usr/bin/python3

import argparse
import json
import os
import shlex
import subprocess
import sys
from threading import Timer
import time
import traceback
from dataclasses import dataclass
from typing import Any, Dict, List, Tuple


@dataclass
class QueryStats:
    index: int
    time: float
    kind: str
    num_results: int
    fixed_length: bool
    bounded_length: bool
    nodes_in_pattern: int


def read_files(in_file, out_file) -> Tuple[List[str], List[str], List[str], Dict[str, Any]]:
    graph_input = []
    simple_queries = []
    complex_queries = []
    responses = []

    with open(in_file) as input:
        line_number = 0
        for line in input:
            line_number += 1
            line = line.strip()
            if line == "" or line.startswith("//"):
                continue

            command = line.split(" ")[0]
            if command in ["PARAMETERS", "ADD"]:
                assert len(simple_queries) + len(complex_queries) == 0, f"Input, line {line_number}: graph is not initialized, but was already queried"
                graph_input.append(line)
            elif command == "GET":
                simple_queries.append(line)
            elif command in ["STARTPOINTS", "ENDPOINTS", "PAIRS"]:
                complex_queries.append(line)
            else:
                assert command == "EXIT", f"Input, line {line_number}: unknown command"

    if out_file is not None:
        with open(out_file) as output:
            for line in output:
                line = line.strip()
                if line == "" or line.startswith("//"):
                    continue

                responses.append(json.loads(line))

        input_len = len(simple_queries) + len(complex_queries)
        output_len = len(responses)
        assert input_len == output_len, f"Number of queries ({input_len}) does not match number of responses ({output_len})"

    return graph_input, simple_queries, complex_queries, responses


def compare_pairs(query, expected, actual, query_context):
    assert len(expected) == 1 and "matches" in expected, f"Invalid PAIRS output: {expected}"
    assert len(actual) == 1 and "matches" in actual, f"Invalid response for PAIRS: {actual}"
    expected_matches = expected["matches"]
    actual_matches = actual["matches"]

    expected_matches.sort(key = lambda m: (m["start"], m["end"]))
    actual_matches.sort(key = lambda m: (m["start"], m["end"]))

    return compare_results(query, {"matches": expected_matches}, {"matches": actual_matches}, query_context)


def compare_nodes(query, expected, actual, query_context):
    assert len(expected) == 3 and "labels" in expected, f"Invalid GET NODE output: {expected}"
    assert len(actual) == 3 and "labels" in actual, f"Invalid response for GET NODE: {actual}"
    expected_labels = expected["labels"]
    actual_labels = actual["labels"]
    expected_labels.sort()
    actual_labels.sort()

    return compare_results(query, expected, actual, query_context)


def compare_results(query, expected, actual, query_context):
    if actual != expected:
        print(f"Error in query no. {query_context}", file=sys.stderr)
        print(f"Query: {query}", file=sys.stderr)
        print("Expected:", file=sys.stderr)
        print(json.dumps(expected, indent=2), file=sys.stderr)
        print("Actual:", file=sys.stderr)
        print(json.dumps(actual, indent=2), file=sys.stderr)
        return False
    return True


def assert_correct_result(query, expected, actual, query_context):
    if query.startswith("PAIRS"):
        success = compare_pairs(query, expected, actual, query_context)
    elif line.startswith("GET NODE"):
        success = compare_nodes(line, expected, actual, query_context)
    else:
        success = compare_results(query, expected, actual, query_context)

    if not success:
        proc.terminate()
        os._exit(1)


def stats_for_query(query_index, time, query_str, result):
    if query_str.startswith("STARTPOINTS"):
        assert "startpoints" in result, f"Invalid response for STARTPOINTS: {result}"
        kind = "S"
        num_results = len(result["startpoints"])
    elif query_str.startswith("ENDPOINTS"):
        assert "endpoints" in result, f"Invalid response for ENDPOINTS: {result}"
        kind = "E"
        num_results = len(result["endpoints"])
    else:
        assert query_str.startswith("PAIRS")
        assert "matches" in result, f"Invalid response for PAIRS: {result}"
        kind = "P"
        num_results = len(result["matches"])

    fixed_length = "}" not in query_str
    bounded_length = "-}" not in query_str and "- }" not in query_str
    nodes_in_pattern = query_str.count(")")
    return QueryStats(query_index, time, kind, num_results, fixed_length, bounded_length, nodes_in_pattern)


def stats_to_json(file, startup_time, query_stats):
    query_time = sum(s.time for s in query_stats)

    time = []
    kind = []
    num_results = []
    fixed_length = []
    bounded_length = []
    nodes_in_pattern = []
    for s in query_stats:
        time.append(s.time)
        kind.append(s.kind)
        num_results.append(s.num_results)
        fixed_length.append(s.fixed_length)
        bounded_length.append(s.bounded_length)
        nodes_in_pattern.append(s.nodes_in_pattern)

    return {
        "file": file,
        "total_time": startup_time + query_time,
        "startup_time": startup_time,
        "total_query_time": query_time,
        "time": time,
        "kind": kind,
        "num_results": num_results,
        "fixed_length": fixed_length,
        "bounded_length": bounded_length,
        "nodes_in_pattern": nodes_in_pattern,
    }


####################
#####   Main   #####
####################

if __name__ == "__main__":
    parser = argparse.ArgumentParser()

    parser.add_argument("input", nargs="+", help="Input files (.in)")
    parser.add_argument("-v", "--verbose", action="store_true")
    parser.add_argument("-n", "--no-outfile", action="store_true",
                        help="Run without expected output, print output instead")
    parser.add_argument("-g", "--graph",
                        help="Use a separate file with the input graph data (only read queries from the .in file)")
    parser.add_argument("--execute", default="./execute",
                        help="Specifies how to call the child process which is tested/benchmarked")
    parser.add_argument("--timeout", type=int, default=300,
                        help="Time limit for each file in seconds (0 = unlimited). Terminates with an error if the timeout is reached")

    output_options = parser.add_mutually_exclusive_group()
    output_options.add_argument("-j", "--json", action="store_true",
                                help="Provide JSON output with detailed stats")
    output_options.add_argument("-t", "--timings", action="store_true",
                                help="Print overall timings")

    args = parser.parse_args()


    if args.graph is not None:
        separate_input = []
        with open(args.graph) as graph:
            line_number = 0
            for line in graph:
                line_number += 1
                line = line.strip()
                if line == "" or line.startswith("//"):
                    continue

                command = line.split(" ")[0]
                assert command in ["PARAMETERS", "ADD"], f"Graph input, line {line_number}: unknown command"
                separate_input.append(line)

        if len(separate_input) == 0:
            print(f"Error: file contains no graph input: {separate_input}", file=sys.stderr)
            os._exit(1)


    for in_file in args.input:
        assert args.no_outfile or in_file.endswith(".in"), f"Invalid input file, must have '.in' ending: {in_file}"
        out_file = None if args.no_outfile else in_file[0:-3] + ".out"

        if args.verbose:
            print(f"Reading file: {in_file}", file=sys.stderr)

        graph_input, simple_queries, complex_queries, responses = read_files(in_file, out_file)

        if args.graph is not None:
            graph_input = separate_input
        elif len(graph_input) == 0:
            print(f"Error: file contains no graph input: {in_file}", file=sys.stderr)
            print(f"Perhaps you intended to use --graph to specify a separate graph input file?", file=sys.stderr)
            os._exit(1)


        proc = subprocess.Popen(shlex.split(args.execute), stdin=subprocess.PIPE,
                                stdout=subprocess.PIPE, text=True, shell=False)
        start_time = time.perf_counter()

        def apply_timeout():
            proc.terminate()
            print(f"Timeout reached, canceling execution! ({in_file})", file=sys.stderr)
            os._exit(1)

        timer = None
        if args.timeout > 0:
            timer = Timer(args.timeout, apply_timeout)
            timer.start()

        for line in graph_input:
            proc.stdin.write(line + "\n")
            proc.stdin.flush()

        query_index = 0
        try:
            for line in simple_queries:
                proc.stdin.write(line + "\n")
                proc.stdin.flush()
                actual = json.loads(proc.stdout.readline())
                query_index += 1

                if args.no_outfile:
                    print(json.dumps(actual))
                else:
                    query_context = f"{query_index} ({in_file})"
                    expected = responses[query_index - 1]
                    assert_correct_result(line, expected, actual, query_context)

            init_time = 0
            query_stats = []
            for line in complex_queries:
                query_start = time.perf_counter()
                proc.stdin.write(line + "\n")
                proc.stdin.flush()
                response = proc.stdout.readline()
                query_end = time.perf_counter()
                query_time = query_end - query_start

                if init_time == 0:
                    init_time = query_end
                    if args.verbose:
                        print(f"Took {init_time - start_time:.3} s for startup", file=sys.stderr)

                actual = json.loads(response)
                query_index += 1
                if args.verbose:
                    print(f"Completed query no. {query_index}: {line}; time: {query_time:.3} s", file=sys.stderr)

                if args.no_outfile:
                    print(json.dumps(actual))
                else:
                    query_context = f"{query_index} ({in_file})"
                    expected = responses[query_index - 1]
                    assert_correct_result(line, expected, actual, query_context)

                stats = stats_for_query(query_index - len(simple_queries), query_time, line, actual)
                query_stats.append(stats)

        except Exception as e:
            error_msg = traceback.format_exc()
            query_context = f"{query_index} ({in_file})"
            print(f"Exception in query no. {query_context}:", file=sys.stderr)
            print(f"Query: {line}", file=sys.stderr)
            print(error_msg, file=sys.stderr)
            proc.terminate()
            os._exit(1)

        proc.stdin.write("EXIT\n")
        proc.stdin.close()
        proc.wait()

        if timer is not None:
            timer.cancel()

        if args.json:
            print(json.dumps(stats_to_json(in_file, init_time - start_time, query_stats)))
        elif args.timings:
            startup_time = init_time - start_time
            query_time = sum(s.time for s in query_stats)
            max_query_time = max(s.time for s in query_stats)

            print(f"Input file:         {in_file}")
            print(f"Total time:         {startup_time + query_time:.4} s")
            print(f"Startup time:       {startup_time:.4} s")
            print(f"Total query time:   {query_time:.4} s")
            print(f"Max query time:     {max_query_time:.4} s")
            print(f"Number of queries:  {len(complex_queries)}")
        elif not args.no_outfile:
            print(f"Success: {in_file}", file=sys.stderr)
