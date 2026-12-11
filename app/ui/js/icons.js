(function (T) {
  "use strict";
  /* Original 16px line icons drawn for Tandem (1.5px round strokes, currentColor). Not derived from any third-party icon set. */
  const P = {
    back: "M13 8H3M7.5 3.5L3 8l4.5 4.5",
    forward: "M3 8h10M8.5 3.5L13 8l-4.5 4.5",
    reload: "M12.8 8A4.8 4.8 0 1 1 11.4 4.6M12.5 2.4v2.8H9.7",
    close: "M4 4l8 8M12 4l-8 8",
    home: "M2.5 7.5L8 3l5.5 4.5M4 6.8V13h8V6.8",
    star: "M8 2.2l1.8 3.7 4 .6-2.9 2.8.7 4L8 11.4 4.4 13.3l.7-4L2.2 6.5l4-.6z",
    lock: "M4.5 7.2h7v5.8h-7zM6 7.2V5.3a2 2 0 0 1 4 0v1.9",
    shield: "M8 2l5 1.8v3.6c0 3-2.1 5.1-5 6.6-2.9-1.5-5-3.6-5-6.6V3.8z",
    info: "M8 14A6 6 0 1 0 8 2a6 6 0 0 0 0 12zM8 7.4v3.4M8 5.2v.1",
    menu: "M2.5 4.5h11M2.5 8h11M2.5 11.5h11",
    dots: "M3.5 8h.01M8 8h.01M12.5 8h.01",
    plus: "M8 3v10M3 8h10",
    puzzle: "M3 6h2.5a1.5 1.5 0 1 1 3 0H11v2.5a1.5 1.5 0 1 1 0 3V13H3z",
    minus: "M3 8h10",
    phone: "M5 2.5h6v11H5zM7.2 11.8h1.6",
    search: "M7 12a5 5 0 1 0 0-10 5 5 0 0 0 0 10zM11 11l3 3",
    bookmark: "M4.5 2.5h7v11L8 10.8 4.5 13.5z",
    download: "M8 2.5v8M4.8 7.6L8 10.8l3.2-3.2M3 13.5h10",
    history: "M2.5 8a5.5 5.5 0 1 0 1.8-4M2.5 3v2.6h2.6M8 5v3.2l2 1.3",
    sparkle: "M8 2.2l1.3 3.6 3.6 1.3-3.6 1.3L8 12l-1.3-3.6L3.1 7.1l3.6-1.3zM12.6 11.4l.5 1.3 1.3.5-1.3.5-.5 1.3-.5-1.3-1.3-.5 1.3-.5z",
    note: "M3.5 2.5h9v11h-9zM5.7 6h4.6M5.7 8.5h4.6M5.7 11h2.4",
    reading: "M2.5 3.5c2-.8 4-.8 5.5.6 1.5-1.4 3.5-1.4 5.5-.6v9c-2-.8-4-.8-5.5.6-1.5-1.4-3.5-1.4-5.5-.6zM8 4.1v9",
    window: "M2.5 3.5h11v9h-11zM2.5 6.5h11M6 6.5v6",
    memory: "M5 2.5v2M8 2.5v2M11 2.5v2M5 11.5v2M8 11.5v2M11 11.5v2M3.5 4.5h9v7h-9zM6.2 7h3.6v2H6.2z",
    sliders: "M2.5 5h4.2M10.3 5h3.2M2.5 11h2.2M8.3 11h5.2M8.5 3.2a1.8 1.8 0 1 1 0 3.6 1.8 1.8 0 0 1 0-3.6zM6.5 9.2a1.8 1.8 0 1 1 0 3.6 1.8 1.8 0 0 1 0-3.6z",
    panel: "M2.5 3.5h11v9h-11zM6.5 3.5v9",
    chevD: "M4 6l4 4 4-4",
    chevR: "M6 4l4 4-4 4",
    chevL: "M10 4L6 8l4 4",
    check: "M3.5 8.5l3 3 6-7",
    trash: "M3 4.5h10M6.5 4.5v-2h3v2M4.5 4.5l.6 8.5h5.8l.6-8.5M7 7v4M9 7v4",
    folder: "M2.5 4.5v8h11v-7H8L6.8 4h-4.3z",
    pin: "M9.6 2.5l3.9 3.9-1.7.6-2.2 2.2.2 2.8-.9.9L5.5 8.5l-3 3M6.6 6.5l2.9-2.9",
    moon: "M12.5 9.5A5 5 0 0 1 6.5 3.5a5 5 0 1 0 6 6z",
    swap: "M3 5.5h9.5M10 3l2.5 2.5L10 8M13 10.5H3.5M6 8l-2.5 2.5L6 13",
    external: "M9 2.5h4.5V7M13.5 2.5L7.5 8.5M6.5 4h-3v8.5H12V9.5",
    edit: "M10.5 3l2.5 2.5-7 7H3.5V10z",
    layers: "M8 2.5l5.5 3L8 8.5 2.5 5.5zM2.5 8.5L8 11.5l5.5-3M2.5 11L8 14l5.5-3",
    globe: "M8 14A6 6 0 1 0 8 2a6 6 0 0 0 0 12zM2.5 8h11M8 2c2 1.8 2 10.2 0 12M8 2c-2 1.8-2 10.2 0 12",
    cloud: "M5 12.5a2.8 2.8 0 0 1-.4-5.5 3.6 3.6 0 0 1 7 .8 2.4 2.4 0 0 1-.1 4.7z",
    clock: "M8 14A6 6 0 1 0 8 2a6 6 0 0 0 0 12zM8 4.8V8l2.2 1.4",
    grid: "M2.5 2.5h4.5v4.5H2.5zM9 2.5h4.5v4.5H9zM2.5 9h4.5v4.5H2.5zM9 9h4.5v4.5H9z",
    warn: "M8 2.5l6 10.5H2zM8 6.5v3M8 11v.1",
    keyboard: "M2 4.5h12v7H2zM4.5 7h.01M7 7h.01M9.5 7h.01M12 7h.01M5 9.5h6",
    cmd: "M3 3.5l4 4.5-4 4.5M8.5 12.5h4.5",
    paint: "M8 2.5c3.5 0 5.5 2.2 5.5 4.5 0 1.8-1.4 2.5-2.7 2.5H9.4c-.8 0-1.2.7-.8 1.4.4.7.1 1.6-.9 1.6C5 12.5 2.5 10.5 2.5 8c0-3 2.5-5.500 5.500-5.500zM5.500 7h.01M8 5.500h.01M10.500 7h.01",
    bolt: "M9 2L3.500 9H8l-1 5 5.500-7H8z",
    tabs: "M2.5 5.500h4l1-1.500h6v8h-11z",
    layout: "M2.500 3.500h11v9h-11zM2.500 6.500h11",
    zoom: "M7 12a5 5 0 1 0 0-10 5 5 0 0 0 0 10zM11 11l3 3M5.200 7h3.600M7 5.200v3.600",
    copy: "M5.500 5.500h7v8h-7zM3.500 10.500v-8h7",
    undo: "M3 6.500h6.500a3.500 3.500 0 0 1 0 7H6M5.500 4L3 6.500 5.500 9",
    file: "M4 2.500h5l3 3v8H4zM9 2.500v3h3",
    sound: "M3 6.500h2.500L9 3.500v9L5.500 9.500H3zM11.500 6a3 3 0 0 1 0 4",
    muted: "M3 6.500h2.500L9 3.500v9L5.500 9.500H3zM11 6.500l3 3M14 6.500l-3 3",
    camera: "M2.5 5h2.5l1-1.500h4L11 5h2.500v7.500h-11zM8 10.800a2.200 2.200 0 1 0 0-4.400 2.200 2.200 0 0 0 0 4.400z",
    reader: "M3.5 2.5h9v11h-9zM5.5 5.5h5M5.5 8h5M5.5 10.5h3",
    winMin: "M2 8.500h12",
    winMax: "M2.500 2.500h11v11h-11z",
    winRestore: "M5 5h8.500v8.500H5zM2.500 11V2.500H11",
    winClose: "M2.500 2.500l11 11M13.500 2.500l-11 11",
    tandem: "M5.800 13a3.200 3.200 0 1 0 0-6.400 3.200 3.200 0 0 0 0 6.400zM10.200 9.400a3.200 3.200 0 1 0 0-6.400 3.200 3.200 0 0 0 0 6.400z",
    print: "M4.5 6V2.5h7V6M4.5 11.5h-2v-5h11v5h-2M4.5 9.5h7v4h-7z",
    textSmaller: "M2 12.5L5.5 3.5l3.500 9M3.200 9.500h4.600M10.500 8h3.500",
    textLarger: "M2 12.5L5.5 3.5l3.500 9M3.200 9.500h4.600M10.500 8h3.500M12.250 6.250v3.500",
    thermo: "M8 2.500a1.500 1.500 0 0 0-1.500 1.500v5a3 3 0 1 0 3 0V4A1.500 1.500 0 0 0 8 2.500z",
  };
  function icon(name, size, cls) {
    const s = document.createElement("span");
    s.className = "ico" + (cls ? " " + cls : "");
    const px = (size || 16) / 16 + "rem";
    s.style.width = px;
    s.style.height = px;
    s.innerHTML = '<svg viewBox="0 0 16 16" width="100%" height="100%" aria-hidden="true"><path d="' + (P[name] || P.info) + '"/></svg>';
    return s;
  }
  T.icon = icon;
  T.iconNames = Object.keys(P);
})((window.T = window.T || {}));
