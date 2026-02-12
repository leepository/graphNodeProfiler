# graph-node-profiler

LangGraph 노드 프로파일러. Rust로 구현된 고성능 Python 패키지.

LangGraph로 구성한 그래프의 모든 노드에 대해 실행 지표를 수집하고, 다크 테마의 인터랙티브 HTML 리포트를 생성합니다.

## 수집 지표

- 노드별 시작 시각 / 종료 시각 / 수행 시간
- 노드별 동작 성공 여부
- 수행 속도가 느린 노드 표기 (임계값 설정 가능)
- 동작 실패 시 에러 메시지 표기

## 설치

```bash
# 빌드 도구
pip install maturin

# 개발 모드 설치
maturin develop

# 또는 wheel 빌드
maturin build --release
pip install target/wheels/*.whl
```

### 요구사항

- Python >= 3.9
- Rust toolchain (rustc, cargo)
- `langgraph >= 0.2`

## 사용법

### 동기 (Synchronous)

```python
from langgraph.graph import StateGraph, START, END
from graph_node_profiler import GraphProfiler

# 그래프 구성
graph = StateGraph(MyState)
graph.add_node("step_1", step_1_fn)
graph.add_node("step_2", step_2_fn)
graph.add_edge(START, "step_1")
graph.add_edge("step_1", "step_2")
graph.add_edge("step_2", END)
compiled = graph.compile()

# 프로파일링 실행
profiler = GraphProfiler(compiled, slow_threshold=1.0)
result = profiler.invoke({"messages": [], "result": ""})

print(profiler.last_report_path)
# .profile/CompiledStateGraph_20260212_171809.html
```

### 비동기 (Asynchronous)

```python
profiler = GraphProfiler(compiled, slow_threshold=1.0)
result = await profiler.ainvoke({"messages": [], "result": ""})
```

### 옵션

| 파라미터 | 타입 | 기본값 | 설명 |
|---|---|---|---|
| `graph` | `CompiledStateGraph` | (필수) | 컴파일된 LangGraph |
| `slow_threshold` | `float` | `1.0` | 느린 노드 판정 임계값 (초) |
| `output_dir` | `str` | `".profile"` | HTML 리포트 출력 디렉토리 |
| `graph_name` | `str` | 자동 감지 | 리포트에 표시할 그래프 이름 |

## 출력

프로젝트 루트의 `.profile/` 디렉토리에 HTML 파일이 생성됩니다.

```
.profile/
├── latest.html                          # 가장 최근 리포트
├── SuccessfulGraph_20260212_171809.html  # 타임스탬프 포함 리포트
└── FailingGraph_20260212_171810.html
```

### HTML 리포트 구성

- **Summary Bar** — 그래프 이름, 총 수행 시간, 노드 수, 실패/느린 노드 수
- **SVG 노드 그래프** — 다크 테마 노드 그래프 시각화
  - 성공 노드: 녹색 헤더 + ✓ 아이콘
  - 실패 노드: 빨간 헤더 + ✗ 아이콘 + 에러 메시지
  - 느린 노드: 주황 헤더 + ⚠ SLOW 배지
  - Bezier 곡선 엣지, 입출력 핀, 줌/팬 지원
- **Detail Table** — 전체 노드의 시작/종료 시각, 수행 시간, 상태, 에러 정보

## 프로젝트 구조

```
graph-node-profiler/
├── Cargo.toml                         # Rust 프로젝트 설정
├── pyproject.toml                     # Python 패키지 설정 (maturin)
├── src/
│   ├── lib.rs                         # PyO3 모듈 + 리포트 생성 엔트리
│   ├── profile.rs                     # NodeProfile, EdgeInfo 데이터 구조체
│   ├── layout.rs                      # Sugiyama 스타일 DAG 레이아웃 알고리즘
│   └── html.rs                        # HTML/SVG 리포트 생성기
├── python/graph_node_profiler/
│   ├── __init__.py                    # 패키지 export
│   └── profiler.py                    # LangGraph 통합 (동기/비동기)
└── examples/
    └── basic_usage.py                 # 사용 예제
```

## 기술 스택

- **Rust** (PyO3) — 레이아웃 계산, HTML 생성, 파일 I/O
- **Python** — LangGraph 콜백 통합, 프로파일링 데이터 수집
- **maturin** — Rust → Python 패키지 빌드

## 라이선스

MIT
