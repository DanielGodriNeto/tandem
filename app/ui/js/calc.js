(function (T) {
  "use strict";
  /* Calculator for the address bar. A small recursive-descent parser: the text is never passed to eval. */
  const MAX_LEN = 100, MAX_DEPTH = 20, DIGITS = 12;
  const FUNCS = { sqrt: Math.sqrt, abs: Math.abs, round: Math.round, floor: Math.floor, ceil: Math.ceil, sin: Math.sin, cos: Math.cos, tan: Math.tan, ln: Math.log, log: Math.log10 };
  const CONSTS = { pi: Math.PI };
  const TOKEN = /\s*(?:(\d+(?:[.,]\d+)?(?:e[+-]?\d+)?|[.,]\d+)|([a-z]+)|([-+*/^%()×÷]))/y;
  const DATE = /^(?:\d{4}-\d{1,2}-\d{1,2}|\d{1,2}[/.-]\d{1,2}[/.-]\d{2,4})$/;
  const PERCENT_OF = /^(\d+(?:[.,]\d+)?)\s*%\s*(?:of|de)\s+(.+)$/;

  /* Tokens: {n: number} | {f: name} | {o: operator}. Returns null when anything else is in the text. */
  function tokenize(text) {
    const out = [];
    let at = 0;
    while (at < text.length) {
      TOKEN.lastIndex = at;
      const m = TOKEN.exec(text);
      if (!m) return /^\s*$/.test(text.slice(at)) ? out : null;
      at = TOKEN.lastIndex;
      if (m[1] !== undefined) out.push({ n: Number(m[1].replace(",", ".")) });
      else if (m[2] === "x") out.push({ o: "*" });
      else if (m[2] !== undefined) out.push({ f: m[2] });
      else out.push({ o: m[3] === "×" ? "*" : m[3] === "÷" ? "/" : m[3] });
    }
    return out;
  }

  class Parser {
    constructor(tokens) { this.t = tokens; this.i = 0; this.depth = 0; this.real = false; }
    peek() { return this.t[this.i]; }
    isOp(o) { const k = this.peek(); return !!k && k.o === o; }
    fail() { throw new Error("calc"); }

    expr() {
      let v = this.term();
      while (this.isOp("+") || this.isOp("-")) { const o = this.t[this.i++].o; const r = this.term(); v = o === "+" ? v + r : v - r; this.real = true; }
      return v;
    }
    term() {
      let v = this.unary();
      while (this.isOp("*") || this.isOp("/") || this.isOp("%")) {
        const o = this.t[this.i++].o, r = this.unary();
        v = o === "*" ? v * r : o === "/" ? v / r : v % r;
        this.real = true;
      }
      return v;
    }
    unary() {
      if (this.isOp("-")) { this.i++; return -this.unary(); }
      if (this.isOp("+")) { this.i++; return this.unary(); }
      return this.power();
    }
    power() {
      const base = this.atom();
      if (!this.isOp("^")) return base;
      this.i++;
      this.real = true;
      return Math.pow(base, this.unary());
    }
    atom() {
      const k = this.t[this.i++];
      if (!k) this.fail();
      if (k.n !== undefined) return k.n;
      if (k.o === "(") return this.group();
      if (k.f !== undefined && Object.hasOwn(CONSTS, k.f)) return CONSTS[k.f];
      if (k.f !== undefined && Object.hasOwn(FUNCS, k.f) && this.isOp("(")) { this.i++; this.real = true; return FUNCS[k.f](this.group()); }
      return this.fail();
    }
    /* After "(": parses up to the matching ")". */
    group() {
      if (++this.depth > MAX_DEPTH) this.fail();
      const v = this.expr();
      if (!this.isOp(")")) this.fail();
      this.i++;
      this.depth--;
      return v;
    }
  }

  function parse(text) {
    const tokens = tokenize(text);
    if (!tokens || !tokens.length) return null;
    const p = new Parser(tokens);
    try {
      const v = p.expr();
      return p.i === tokens.length && p.real ? v : null;
    } catch (e) {
      if (e.message === "calc") return null;
      throw e;
    }
  }

  function show(v) {
    if (typeof v !== "number" || !Number.isFinite(v) || Math.abs(v) >= 1e21) return null;
    return String(Number(v.toPrecision(DIGITS)));
  }

  /* The result as text, or null when the input is not a calculation. */
  function evaluate(input) {
    const text = String(input || "").trim().toLowerCase();
    if (!text || text.length > MAX_LEN || DATE.test(text)) return null;
    const of = PERCENT_OF.exec(text);
    if (of) {
      const rest = parse(of[2]) ?? (/^[\d.,]+$/.test(of[2]) ? Number(of[2].replace(",", ".")) : null);
      return rest === null ? null : show((Number(of[1].replace(",", ".")) * rest) / 100);
    }
    return show(parse(text));
  }

  T.calc = { evaluate };
})((window.T = window.T || {}));
