"""
graph-node-profiler: A high-performance node profiler for LangGraph.

Profiles all nodes in a LangGraph graph, collecting execution timing,
success/failure status, and generating visual HTML reports.
"""

from graph_node_profiler._core import EdgeInfo, NodeProfile, generate_report
from graph_node_profiler.profiler import GraphProfiler

__all__ = [
    "GraphProfiler",
    "NodeProfile",
    "EdgeInfo",
    "generate_report",
]

__version__ = "0.1.0"
