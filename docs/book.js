/* Worm Arena 학습 가이드 — 공유 셸: 사이드바/페이저/테마/Rust 하이라이터 */
(function () {
  var TOC = [
    { group: "기반", file: "ch01-architecture.html", title: "1. 플러그인 경계와 상태 전이의 실제 타이밍" },
    { group: "기반", file: "ch02-ecs-data.html", title: "2. ECS 데이터 설계 — 쿼리 충돌과 변화 감지의 내부" },
    { group: "기반", file: "ch03-events.html", title: "3. Message vs Observer — 커맨드 플러시의 의미론" },
    { group: "기반", file: "ch04-scheduling.html", title: "4. 스케줄과 시간 — FixedUpdate 누적기와 세 개의 시계" },
    { group: "BSN", file: "ch05-bsn.html", title: "5. BSN — 씬 합성·패칭·동적 생성" },
    { group: "BSN", file: "ch06-bsn-internals.html", title: "6. bsn! 매크로 내부 — 파서를 읽고 함정을 역추적하기" },
    { group: "시뮬레이션", file: "ch07-body-model.html", title: "7. WormBody 자료구조 — 경로 추적 바디의 산술" },
    { group: "시뮬레이션", file: "ch08-simulation.html", title: "8. 시뮬레이션 시스템 — 의도/상태 분리와 캐시 공유" },
    { group: "멀티플레이", file: "ch09-netcode.html", title: "9. renet2 코어 통합 — RC 엔진에서의 넷코드" },
    { group: "멀티플레이", file: "ch10-interpolation.html", title: "10. 스냅샷 보간과 바디 재구성" },
    { group: "실전", file: "ch11-rc-survival.html", title: "11. RC 엔진 생존기 — ground truth와 디버깅 연대기" },
    { group: "실전", file: "ch12-robustness.html", title: "12. 견고성 — 강등 설계와 ECS 테스트 전략" }
  ];

  var current = document.body.getAttribute("data-page") || "";
  var index = -1;
  TOC.forEach(function (e, i) { if (e.file === current) index = i; });

  /* ---------- 셸 DOM 구성 ---------- */
  var page = document.getElementById("page");
  var sidebar = document.createElement("nav");
  sidebar.id = "sidebar";
  var brand = '<div class="brand"><a href="index.html"><h1>🪱 Worm Arena</h1>' +
    '<p>전문가적 Bevy 0.19 코드 학습 가이드</p></a></div>';
  var nav = "", lastGroup = null;
  TOC.forEach(function (e) {
    if (e.group !== lastGroup) {
      nav += '<div class="nav-group">' + e.group + "</div>";
      lastGroup = e.group;
    }
    nav += '<a class="nav-item' + (e.file === current ? " active" : "") + '" href="' + e.file + '">' +
      e.title + "</a>";
  });
  sidebar.innerHTML = brand + nav;

  var content = document.createElement("div");
  content.id = "content";
  var topbar = document.createElement("div");
  topbar.id = "topbar";
  var crumbText = index >= 0 ? TOC[index].group + " › " + TOC[index].title : "목차";
  topbar.innerHTML =
    '<button id="toggle-sidebar" title="사이드바">☰</button>' +
    '<span id="crumb">' + crumbText + "</span>" +
    '<span style="flex:1"></span>' +
    '<button id="toggle-theme" title="다크/라이트">◐</button>';

  document.body.insertBefore(sidebar, document.body.firstChild);
  document.body.insertBefore(content, page);
  content.appendChild(topbar);
  content.appendChild(page);

  /* 페이저 */
  if (index >= 0) {
    var pager = document.createElement("div");
    pager.className = "pager";
    var prev = TOC[index - 1], next = TOC[index + 1];
    pager.innerHTML =
      (prev
        ? '<a href="' + prev.file + '"><span class="dir">← 이전</span><br><span class="label">' + prev.title + "</span></a>"
        : '<a href="index.html"><span class="dir">←</span><br><span class="label">목차로</span></a>') +
      (next
        ? '<a class="next" href="' + next.file + '"><span class="dir">다음 →</span><br><span class="label">' + next.title + "</span></a>"
        : '<a class="ghost"></a>');
    page.appendChild(pager);
  }
  var footer = document.createElement("footer");
  footer.textContent = "bsn 프로젝트 학습 노트 · Bevy 0.19.0-rc.2 · 모든 코드는 저장소 실소스 발췌";
  content.appendChild(footer);

  /* ---------- 토글 ---------- */
  document.getElementById("toggle-sidebar").addEventListener("click", function () {
    if (window.innerWidth <= 900) sidebar.classList.toggle("open");
    else { sidebar.classList.toggle("hidden"); content.classList.toggle("full"); }
  });
  function applyTheme(t) {
    document.documentElement.setAttribute("data-theme", t);
    try { localStorage.setItem("bsn-theme", t); } catch (e) {}
  }
  document.getElementById("toggle-theme").addEventListener("click", function () {
    applyTheme(document.documentElement.getAttribute("data-theme") === "dark" ? "light" : "dark");
  });
  var saved = null;
  try { saved = localStorage.getItem("bsn-theme"); } catch (e) {}
  applyTheme(saved || (window.matchMedia("(prefers-color-scheme: dark)").matches ? "dark" : "light"));

  /* ---------- 미니 Rust 하이라이터 ---------- */
  var KEYWORDS = /\b(fn|let|mut|pub|use|mod|impl|struct|enum|trait|for|in|if|else|while|loop|match|return|self|Self|crate|super|move|ref|as|where|dyn|const|static|break|continue|true|false|async|await|unsafe)\b/g;
  var TYPES = /\b([A-Z][A-Za-z0-9_]*)\b/g;
  var NUMBERS = /\b(\d[\d_]*\.?\d*(?:e-?\d+)?(?:f32|f64|u8|u16|u32|u64|usize|i32|i64)?)\b/g;
  function esc(s) {
    return s.replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;");
  }
  function highlight(codeEl) {
    if (codeEl.className.indexOf("rust") === -1) return;
    var src = codeEl.textContent, out = "", i = 0;
    while (i < src.length) {
      if (src[i] === "/" && src[i + 1] === "/") {
        var nl = src.indexOf("\n", i); if (nl === -1) nl = src.length;
        out += '<span class="c">' + esc(src.slice(i, nl)) + "</span>"; i = nl; continue;
      }
      if (src[i] === '"') {
        var j = i + 1;
        while (j < src.length && (src[j] !== '"' || src[j - 1] === "\\")) j++;
        out += '<span class="s">' + esc(src.slice(i, j + 1)) + "</span>"; i = j + 1; continue;
      }
      if (src[i] === "#" && src[i + 1] === "[") {
        var k = src.indexOf("]", i); if (k === -1) k = src.length;
        out += '<span class="a">' + esc(src.slice(i, k + 1)) + "</span>"; i = k + 1; continue;
      }
      var stop = src.length;
      ["//", '"', "#["].forEach(function (tok) {
        var p = src.indexOf(tok, i + 1);
        if (p !== -1 && p < stop) stop = p;
      });
      out += esc(src.slice(i, stop))
        .replace(/\b([a-z_][a-z0-9_]*)!/g, '<span class="m">$1!</span>')
        .replace(KEYWORDS, '<span class="k">$1</span>')
        .replace(TYPES, '<span class="t">$1</span>')
        .replace(NUMBERS, '<span class="n">$1</span>');
      i = stop;
    }
    codeEl.innerHTML = out;
  }
  document.querySelectorAll("pre code").forEach(function (codeEl) {
    var tag = document.createElement("span");
    tag.className = "lang-tag";
    tag.textContent = codeEl.className.indexOf("rust") !== -1 ? "rust" : "text";
    codeEl.parentElement.appendChild(tag);
    highlight(codeEl);
  });
})();
