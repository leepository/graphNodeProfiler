"""Basic usage example of graph-node-profiler with LangGraph."""

import asyncio
import time
from typing import TypedDict

from langgraph.graph import END, START, StateGraph

from graph_node_profiler import GraphProfiler


# Define a simple state
class MyState(TypedDict):
    messages: list[str]
    result: str


# Define node functions with varying execution times
def fast_node(state: MyState) -> dict:
    """A fast-executing node."""
    time.sleep(0.05)
    return {"messages": state["messages"] + ["fast_node done"]}


def slow_node(state: MyState) -> dict:
    """A deliberately slow node (will be flagged)."""
    time.sleep(1.5)  # Exceeds default 1.0s threshold
    return {"messages": state["messages"] + ["slow_node done"]}


def normal_node(state: MyState) -> dict:
    """A normal-speed node."""
    time.sleep(0.3)
    return {"messages": state["messages"] + ["normal_node done"]}


def failing_node(state: MyState) -> dict:
    """A node that raises an error."""
    time.sleep(0.1)
    raise ValueError("Something went wrong in this node!")


def router(state: MyState) -> str:
    """Conditional edge: route based on message count."""
    if len(state["messages"]) > 2:
        return "finish"
    return "continue"


def finish_node(state: MyState) -> dict:
    """Final processing node."""
    time.sleep(0.2)
    return {"result": f"Done! Processed {len(state['messages'])} messages"}


# ─── Example 1: Successful graph ───────────────────────────────────
def run_successful_graph():
    print("=== Example 1: Successful Graph ===")

    graph = StateGraph(MyState)
    graph.add_node("fast_node", fast_node)
    graph.add_node("normal_node", normal_node)
    graph.add_node("slow_node", slow_node)
    graph.add_node("finish", finish_node)

    graph.add_edge(START, "fast_node")
    graph.add_edge("fast_node", "normal_node")
    graph.add_edge("normal_node", "slow_node")
    graph.add_edge("slow_node", "finish")
    graph.add_edge("finish", END)

    compiled = graph.compile()

    profiler = GraphProfiler(compiled, slow_threshold=1.0, graph_name="SuccessfulGraph")
    result = profiler.invoke({"messages": [], "result": ""})

    print(f"Result: {result['result']}")
    print(f"Report: {profiler.last_report_path}")
    print()


# ─── Example 2: Graph with a failing node ──────────────────────────
def run_failing_graph():
    print("=== Example 2: Graph with Failure ===")

    graph = StateGraph(MyState)
    graph.add_node("fast_node", fast_node)
    graph.add_node("failing_node", failing_node)

    graph.add_edge(START, "fast_node")
    graph.add_edge("fast_node", "failing_node")
    graph.add_edge("failing_node", END)

    compiled = graph.compile()

    profiler = GraphProfiler(compiled, graph_name="FailingGraph")
    try:
        profiler.invoke({"messages": [], "result": ""})
    except Exception as e:
        print(f"Expected error: {e}")

    print(f"Report: {profiler.last_report_path}")
    print()


# ─── Example 3: Async graph ────────────────────────────────────────
async def run_async_graph():
    print("=== Example 3: Async Graph ===")

    async def async_fast(state: MyState) -> dict:
        await asyncio.sleep(0.05)
        return {"messages": state["messages"] + ["async_fast done"]}

    async def async_normal(state: MyState) -> dict:
        await asyncio.sleep(0.3)
        return {"messages": state["messages"] + ["async_normal done"]}

    async def async_finish(state: MyState) -> dict:
        await asyncio.sleep(0.1)
        return {"result": "Async done!"}

    graph = StateGraph(MyState)
    graph.add_node("async_fast", async_fast)
    graph.add_node("async_normal", async_normal)
    graph.add_node("async_finish", async_finish)

    graph.add_edge(START, "async_fast")
    graph.add_edge("async_fast", "async_normal")
    graph.add_edge("async_normal", "async_finish")
    graph.add_edge("async_finish", END)

    compiled = graph.compile()

    profiler = GraphProfiler(compiled, graph_name="AsyncGraph")
    result = await profiler.ainvoke({"messages": [], "result": ""})

    print(f"Result: {result['result']}")
    print(f"Report: {profiler.last_report_path}")
    print()


if __name__ == "__main__":
    run_successful_graph()
    run_failing_graph()
    asyncio.run(run_async_graph())
    print("All examples completed! Check the .profile/ directory for HTML reports.")
