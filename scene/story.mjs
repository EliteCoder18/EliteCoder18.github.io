import { CHAPTERS, readChapter, sampleStory } from "./timeline.mjs";

function mount(layout) {
  const stage = layout.querySelector("[data-story-stage]");
  const content = layout.querySelector("[data-story-content]");
  const media = stage.querySelector("[data-story-media]");
  const canvas = stage.querySelector("[data-story-canvas]");
  const toggle = stage.querySelector("[data-story-toggle]");
  const status = stage.querySelector("[data-story-status]");
  const caption = stage.querySelector("[data-story-caption]");
  const meter = stage.querySelector("[data-story-meter]");
  const counter = stage.querySelector("[data-story-counter]");
  const chapters = [...content.querySelectorAll("[data-story-chapter]")];
  const header = document.querySelector(".site-header");
  const compact = window.matchMedia("(max-width: 51.25rem) and (min-height: 31rem), (max-width: 51.25rem) and (orientation: portrait)");
  const preference = window.matchMedia("(prefers-reduced-motion: reduce)");

  let anchors = [];
  let readingLine = 0;
  let finalSpan = 1;
  let animationFrame = 0;
  let exhibit;
  let lastFrame;
  let loading = false;
  let visible = true;
  let suspended = false;
  let paused = preference.matches;

  function captureLayout() {
    const headerHeight = Math.ceil(header?.getBoundingClientRect().height ?? 0);
    const root = document.documentElement;
    root.style.setProperty("--story-header-height", `${headerHeight}px`);
    readingLine = headerHeight + (compact.matches && layout.hasAttribute("data-story-ready")
      ? Math.ceil(stage.getBoundingClientRect().height) + 19
      : 33);
    root.style.setProperty("--story-anchor-offset", `${readingLine}px`);

    const scroll = window.scrollY;
    anchors = chapters.map(section => section.getBoundingClientRect().top + scroll);
    const bottom = root.scrollHeight - window.innerHeight + readingLine;
    finalSpan = Math.max(1, Math.min(window.innerHeight * 0.85, bottom - anchors.at(-1) - 12));
    if (exhibit && media.clientWidth && media.clientHeight) {
      exhibit.resize(media.clientWidth, media.clientHeight);
    }
  }

  function draw() {
    animationFrame = 0;
    if (!exhibit || paused || suspended || !visible) return;

    // Native fragment scrolling can round its destination down by a CSS pixel.
    const position = window.scrollY + readingLine + 1;
    const span = position >= anchors.at(-1) ? finalSpan : window.innerHeight * 0.78;
    const { chapter, progress } = readChapter(position, anchors, span);
    const beat = chapter + progress;
    const pose = sampleStory(chapter, progress);
    lastFrame = { pose, pulse: position / 450 };
    exhibit.render(lastFrame.pose, lastFrame.pulse);
    const landed = chapter === CHAPTERS.length - 1 && progress >= 0.9;
    const label = landed ? "Bitcoin landed" : CHAPTERS[chapter];
    if (caption.textContent !== label) caption.textContent = label;
    const number = `${String(chapter + 1).padStart(2, "0")} / 0${CHAPTERS.length}`;
    if (counter.textContent !== number) counter.textContent = number;
    meter.style.setProperty("--story-progress", String(beat / CHAPTERS.length));
  }

  function requestDraw() {
    if (!animationFrame && exhibit && !paused && !suspended && visible) {
      animationFrame = requestAnimationFrame(draw);
    }
  }

  function renderToggle() {
    toggle.textContent = paused ? "Play animation" : "Pause animation";
  }

  async function start() {
    if (loading || exhibit || paused || suspended) return;
    loading = true;

    try {
      const { createExhibit } = await import("./exhibit.mjs");
      if (paused) return;
      exhibit = createExhibit(canvas);
      const target = document.getElementById(window.location.hash.slice(1));
      const keepFragmentInView = target && Math.abs(target.getBoundingClientRect().top - readingLine) <= 2;
      layout.setAttribute("data-story-ready", "");
      status.hidden = false;
      captureLayout();
      if (keepFragmentInView) target.scrollIntoView({ behavior: "instant" });
      draw();
    } catch (error) {
      suspended = true;
      layout.removeAttribute("data-story-ready");
      status.hidden = true;
      toggle.hidden = true;
      captureLayout();
      console.info("The 3D story is using its static illustration.", error);
    } finally {
      loading = false;
    }
  }

  function refreshLayout() {
    captureLayout();
    if (paused && exhibit && lastFrame && !suspended) exhibit.render(lastFrame.pose, lastFrame.pulse);
    else requestDraw();
  }

  function setPaused(value) {
    paused = value;
    renderToggle();
    if (!paused) {
      start();
      requestDraw();
    }
  }

  toggle.hidden = false;
  renderToggle();
  toggle.addEventListener("click", () => setPaused(!paused));
  preference.addEventListener("change", event => setPaused(event.matches));
  compact.addEventListener("change", refreshLayout);
  window.addEventListener("resize", refreshLayout, { passive: true });
  window.addEventListener("scroll", requestDraw, { passive: true });
  canvas.addEventListener("webglcontextlost", event => {
    event.preventDefault();
    suspended = true;
    layout.removeAttribute("data-story-ready");
    status.hidden = true;
    toggle.hidden = true;
    refreshLayout();
  });
  canvas.addEventListener("webglcontextrestored", () => {
    suspended = false;
    layout.setAttribute("data-story-ready", "");
    status.hidden = false;
    toggle.hidden = false;
    refreshLayout();
  });
  const resize = new ResizeObserver(refreshLayout);
  resize.observe(content);
  resize.observe(media);
  if (header) resize.observe(header);

  const visibility = new IntersectionObserver(([entry]) => {
    visible = entry.isIntersecting;
    if (visible) {
      start();
      requestDraw();
    }
  }, { rootMargin: "100px" });
  visibility.observe(stage);
  captureLayout();
  // Leptos can mount the fragment target after the browser has resolved the initial URL.
  const fragment = document.getElementById(window.location.hash.slice(1));
  if (fragment && window.scrollY === 0) fragment.scrollIntoView({ behavior: "instant" });
  start();
}

function layoutReady() {
  const layout = document.querySelector("[data-story-layout]");
  if (!layout?.querySelector('[data-story-chapter="6"]')) return false;
  mount(layout);
  return true;
}

if (!layoutReady()) {
  const observer = new MutationObserver(() => {
    if (layoutReady()) observer.disconnect();
  });
  observer.observe(document.body, { childList: true, subtree: true });
}
