"""LangGraph profiler integration with sync and async support."""

from __future__ import annotations

import os
import time
from typing import Any, Optional

from langchain_core.callbacks.base import BaseCallbackHandler

from graph_node_profiler._core import EdgeInfo, NodeProfile, generate_report


class _ProfilingCallbackHandler(BaseCallbackHandler):
    """Callback handler that captures per-node timing during graph execution."""

    def __init__(self) -> None:
        self.node_profiles: dict[str, dict[str, Any]] = {}
        self._run_to_node: dict[str, str] = {}

    def on_chain_start(
        self,
        serialized: dict[str, Any],
        inputs: Any,
        *,
        run_id: Any,
        parent_run_id: Any = None,
        tags: Optional[list[str]] = None,
        metadata: Optional[dict[str, Any]] = None,
        **kwargs: Any,
    ) -> None:
        if not metadata:
            return
        node_name = metadata.get("langgraph_node")
        if not node_name:
            return
        # Only track the first (outermost) chain_start per node
        if node_name not in self.node_profiles:
            rid = str(run_id)
            self._run_to_node[rid] = node_name
            self.node_profiles[node_name] = {
                "start_time": time.time(),
                "end_time": None,
                "success": None,
                "error": None,
                "run_id": rid,
            }

    def on_chain_end(
        self,
        outputs: Any,
        *,
        run_id: Any,
        parent_run_id: Any = None,
        **kwargs: Any,
    ) -> None:
        rid = str(run_id)
        node_name = self._run_to_node.get(rid)
        if node_name and node_name in self.node_profiles:
            profile = self.node_profiles[node_name]
            # Only update if this is the tracked run_id for this node
            if profile.get("run_id") == rid:
                profile["end_time"] = time.time()
                profile["success"] = True

    def on_chain_error(
        self,
        error: BaseException,
        *,
        run_id: Any,
        parent_run_id: Any = None,
        **kwargs: Any,
    ) -> None:
        rid = str(run_id)
        node_name = self._run_to_node.get(rid)
        if node_name and node_name in self.node_profiles:
            profile = self.node_profiles[node_name]
            if profile.get("run_id") == rid:
                profile["end_time"] = time.time()
                profile["success"] = False
                profile["error"] = str(error)


def _extract_graph_structure(
    graph: Any,
) -> tuple[list[str], list[tuple[str, str, Optional[str], bool]]]:
    """Extract node names and edges from a compiled LangGraph.

    Returns (node_names, edges) where edges are (source, target, label, conditional).
    """
    node_names: list[str] = []
    edges: list[tuple[str, str, Optional[str], bool]] = []

    try:
        graph_def = graph.get_graph()

        for node_id in graph_def.nodes:
            node_names.append(str(node_id))

        for edge in graph_def.edges:
            source = str(edge.source)
            target = str(edge.target)
            label = getattr(edge, "data", None)
            conditional = getattr(edge, "conditional", False)
            edges.append((source, target, label, conditional))
    except Exception:
        # Fallback: try to extract from the graph's internal structure
        try:
            if hasattr(graph, "nodes"):
                for name in graph.nodes:
                    if name not in ("__start__", "__end__"):
                        node_names.append(str(name))
        except Exception:
            pass

    return node_names, edges


class GraphProfiler:
    """Profile LangGraph node execution and generate HTML reports.

    Wraps a compiled LangGraph to transparently capture per-node metrics:
    - Start time, end time, and duration
    - Success or failure status
    - Slow node detection (configurable threshold)

    Results are written as interactive HTML reports to a `.profile` directory.

    Args:
        graph: A compiled LangGraph (CompiledStateGraph).
        slow_threshold: Duration in seconds above which a node is flagged as slow.
            Defaults to 1.0 second.
        output_dir: Directory for HTML reports. Defaults to ".profile" in the
            current working directory.
        graph_name: Human-readable name for the graph. Auto-detected if not provided.

    Example::

        from langgraph.graph import StateGraph
        from graph_node_profiler import GraphProfiler

        graph = StateGraph(MyState)
        # ... add nodes and edges ...
        compiled = graph.compile()

        profiler = GraphProfiler(compiled)
        result = profiler.invoke({"input": "hello"})
        print(f"Report: {profiler.last_report_path}")

        # Async usage
        result = await profiler.ainvoke({"input": "hello"})
    """

    def __init__(
        self,
        graph: Any,
        slow_threshold: float = 1.0,
        output_dir: Optional[str] = None,
        graph_name: Optional[str] = None,
    ) -> None:
        self._graph = graph
        self._slow_threshold = slow_threshold
        self._output_dir = output_dir or os.path.join(os.getcwd(), ".profile")
        self._graph_name = graph_name or self._detect_graph_name()
        self._last_report_path: Optional[str] = None
        self._last_profiles: dict[str, dict[str, Any]] = {}

    def _detect_graph_name(self) -> str:
        """Try to determine a name for the graph."""
        if hasattr(self._graph, "name"):
            return str(self._graph.name)
        graph_type = type(self._graph).__name__
        return graph_type

    @property
    def last_report_path(self) -> Optional[str]:
        """Path to the most recently generated HTML report."""
        return self._last_report_path

    @property
    def last_profiles(self) -> dict[str, dict[str, Any]]:
        """Raw profiling data from the most recent run."""
        return self._last_profiles

    def invoke(self, input: Any, config: Optional[dict] = None, **kwargs: Any) -> Any:
        """Run the graph with profiling enabled (synchronous).

        Args:
            input: Input to pass to the graph.
            config: Optional LangGraph config dict.
            **kwargs: Additional arguments passed to graph.invoke().

        Returns:
            The graph execution result (same as calling graph.invoke() directly).
        """
        callback = _ProfilingCallbackHandler()
        config = dict(config) if config else {}
        callbacks = list(config.get("callbacks", []))
        callbacks.append(callback)
        config["callbacks"] = callbacks

        session_start = time.time()
        error_raised: Optional[BaseException] = None

        try:
            result = self._graph.invoke(input, config=config, **kwargs)
        except BaseException as e:
            error_raised = e
            raise
        finally:
            session_end = time.time()
            self._finalize_report(callback, session_start, session_end)

        return result

    async def ainvoke(
        self, input: Any, config: Optional[dict] = None, **kwargs: Any
    ) -> Any:
        """Run the graph with profiling enabled (asynchronous).

        Args:
            input: Input to pass to the graph.
            config: Optional LangGraph config dict.
            **kwargs: Additional arguments passed to graph.ainvoke().

        Returns:
            The graph execution result (same as calling graph.ainvoke() directly).
        """
        callback = _ProfilingCallbackHandler()
        config = dict(config) if config else {}
        callbacks = list(config.get("callbacks", []))
        callbacks.append(callback)
        config["callbacks"] = callbacks

        session_start = time.time()
        error_raised: Optional[BaseException] = None

        try:
            result = await self._graph.ainvoke(input, config=config, **kwargs)
        except BaseException as e:
            error_raised = e
            raise
        finally:
            session_end = time.time()
            self._finalize_report(callback, session_start, session_end)

        return result

    def _finalize_report(
        self,
        callback: _ProfilingCallbackHandler,
        session_start: float,
        session_end: float,
    ) -> None:
        """Build NodeProfile objects and generate the HTML report."""
        total_duration_ms = (session_end - session_start) * 1000.0
        slow_threshold_ms = self._slow_threshold * 1000.0

        self._last_profiles = dict(callback.node_profiles)

        # Extract graph structure
        all_node_names, edge_tuples = _extract_graph_structure(self._graph)

        # Build NodeProfile list (excluding special nodes)
        node_profiles: list[NodeProfile] = []
        for name, data in callback.node_profiles.items():
            start_t = data["start_time"]
            end_t = data.get("end_time") or session_end
            duration_ms = (end_t - start_t) * 1000.0
            success = data.get("success", True)
            error_msg = data.get("error")
            is_slow = duration_ms >= slow_threshold_ms and success

            node_profiles.append(
                NodeProfile(
                    name=name,
                    start_time=start_t,
                    end_time=end_t,
                    duration_ms=duration_ms,
                    success=success if success is not None else True,
                    error_message=error_msg,
                    is_slow=is_slow,
                )
            )

        # Build EdgeInfo list
        edge_infos: list[EdgeInfo] = []
        for source, target, label, conditional in edge_tuples:
            edge_infos.append(
                EdgeInfo(
                    source=source,
                    target=target,
                    label=label,
                    conditional=conditional,
                )
            )

        # Generate report via Rust core
        try:
            report_path = generate_report(
                graph_name=self._graph_name,
                nodes=node_profiles,
                edges=edge_infos,
                all_node_names=all_node_names,
                total_duration_ms=total_duration_ms,
                slow_threshold_ms=slow_threshold_ms,
                output_dir=self._output_dir,
            )
            self._last_report_path = report_path
        except Exception as e:
            # Don't let report generation failure break the user's graph execution
            import warnings

            warnings.warn(
                f"graph-node-profiler: Failed to generate report: {e}",
                RuntimeWarning,
                stacklevel=3,
            )
