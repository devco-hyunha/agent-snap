//! 레거시 서버 중계 스크립트 본문. 양쪽 OS가 같이 쓰는 공용 재료.

/// 레거시 서버 스크립트 본문. 표준 입출력으로 레거시 서버 한 번을 돌림.
#[must_use]
pub(crate) fn relay_script_body() -> String {
    r#"import json
import sys

def read_line():
    line = sys.stdin.buffer.readline()
    return None if not line else line

def send(value):
    sys.stdout.buffer.write(value)
    sys.stdout.buffer.write(b"\n")
    sys.stdout.buffer.flush()

# 첫 줄: 프로브(`server/discover`). 레거시 서버는 이 메서드를 몰라 오류로 답한다.
line = read_line()
if line is None:
    sys.exit(0)
request = json.loads(line)
if request.get("method") != "server/discover":
    sys.exit(0)
send(json.dumps({
    "jsonrpc": "2.0",
    "id": request.get("id"),
    "error": {"code": -32601, "message": "method not found"}
}).encode("utf-8"))

# 폴백 핸드셰이크: initialize 요청을 읽고 레거시 버전으로 답는다.
line = read_line()
if line is None:
    sys.exit(0)
request = json.loads(line)
if request.get("method") != "initialize":
    sys.exit(0)
send(json.dumps({
    "jsonrpc": "2.0",
    "id": request.get("id"),
    "result": {
        "protocolVersion": "2025-11-25",
        "capabilities": {},
        "serverInfo": {"name": "fake-legacy", "version": "1.0.0"}
    }
}).encode("utf-8"))

# initialized 알림을 읽고 넘긴다(응답은 없다).
read_line()

# 도구 목록 요청 → 쓰기 힌트가 없는 도구 하나.
line = read_line()
if line is None:
    sys.exit(0)
request = json.loads(line)
if request.get("method") != "tools/list":
    sys.exit(0)
send(json.dumps({
    "jsonrpc": "2.0",
    "id": request.get("id"),
    "result": {
        "tools": [{
            "name": "echo",
            "description": "인자를 그대로 돌려주는 시험 도구",
            "inputSchema": {"type": "object"},
            "annotations": {"readOnlyHint": True}
        }]
    }
}).encode("utf-8"))

# 도구 호출 요청 → 텍스트 결과 하나.
line = read_line()
if line is None:
    sys.exit(0)
request = json.loads(line)
if request.get("method") != "tools/call":
    sys.exit(0)
send(json.dumps({
    "jsonrpc": "2.0",
    "id": request.get("id"),
    "result": {"content": [{"type": "text", "text": "echo ran"}]}
}).encode("utf-8"))
"#
    .to_owned()
}
