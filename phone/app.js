// Claudia on your phone. Talks only to your PC, on your home wifi.
"use strict";
(function () {
  var params = new URLSearchParams(location.search);
  if (params.get("t")) {
    localStorage.setItem("claudia.token", params.get("t"));
    history.replaceState(null, "", "/");
  }
  var token = localStorage.getItem("claudia.token") || "";
  var main = document.getElementById("main");
  var nav = document.getElementById("nav");
  var history_ = [];

  function api(path, opts) {
    opts = opts || {};
    opts.headers = Object.assign({ "x-claudia-token": token }, opts.headers || {});
    return fetch(path, opts).then(function (r) {
      if (r.status === 401) throw new Error("Pair again: scan the code on your PC.");
      return r.text().then(function (t) {
        if (!r.ok) throw new Error(t || "Something went wrong.");
        return t;
      });
    });
  }

  function el(tag, cls, text) {
    var e = document.createElement(tag);
    if (cls) e.className = cls;
    if (text) e.textContent = text;
    return e;
  }

  function copy(text) {
    // The clipboard API needs https, so use the old way on a home network.
    var t = el("textarea");
    t.value = text;
    document.body.append(t);
    t.select();
    try { document.execCommand("copy"); } catch (e) {}
    t.remove();
  }

  function fail(box, e) {
    box.replaceChildren(el("p", "err", e.message || String(e)));
  }

  var tabs = {
    Clipboard: function () {
      var box = el("div");
      main.append(el("p", "note", "Copies from your PC. Turn on Keep my copies in Claudia on the PC."), box);
      api("/api/clips").then(function (t) {
        var list = JSON.parse(t);
        if (!list.length) box.append(el("p", "note", "Nothing yet."));
        list.forEach(function (c) {
          var card = el("div", "card", c.text);
          card.onclick = function () { copy(c.text); card.style.borderColor = "#7c5cff"; };
          box.append(card);
        });
      }).catch(function (e) { fail(box, e); });
    },
    "Scan image": function () {
      var out = el("div");
      var file = el("input");
      file.type = "file";
      file.accept = "image/*";
      file.setAttribute("capture", "environment");
      main.append(el("p", "note", "Take a photo or pick one. The text is read on your PC."), file, out);
      file.onchange = function () {
        if (!file.files[0]) return;
        out.replaceChildren(el("p", "note", "Reading..."));
        toPng(file.files[0]).then(function (png) {
          return api("/api/ocr", { method: "POST", body: png, headers: { "content-type": "image/png" } });
        }).then(function (text) {
          out.replaceChildren(el("div", "card", text));
          var b = el("button", "act", "Copy");
          b.onclick = function () { copy(text); b.textContent = "Copied"; };
          out.append(b);
        }).catch(function (e) { fail(out, e); });
      };
    },
    Chat: function () {
      var log = el("div");
      var q = el("textarea");
      q.placeholder = "Ask Claudia";
      var send = el("button", "act", "Send");
      main.append(log, q, send);
      send.onclick = function () {
        var question = q.value.trim();
        if (!question) return;
        q.value = "";
        log.append(el("div", "card", question));
        send.disabled = true;
        api("/api/chat", { method: "POST", body: JSON.stringify({ history: history_, question: question }) })
          .then(function (a) {
            history_.push({ role: "user", text: question }, { role: "assistant", text: a });
            log.append(el("div", "card", a));
          })
          .catch(function (e) { log.append(el("p", "err", e.message)); })
          .then(function () { send.disabled = false; });
      };
    },
    "Send to PC": function () {
      var t = el("textarea");
      t.placeholder = "Text to put on your PC clipboard";
      var out = el("p", "note");
      var b = el("button", "act", "Send");
      b.onclick = function () {
        api("/api/clip", { method: "POST", body: t.value }).then(function () {
          out.textContent = "Done. Paste it on your PC.";
          t.value = "";
        }).catch(function (e) { out.textContent = e.message; });
      };
      main.append(t, b, out);
    }
  };

  function toPng(file) {
    return createImageBitmap(file).then(function (bmp) {
      var c = document.createElement("canvas");
      var max = 3000, k = Math.min(1, max / Math.max(bmp.width, bmp.height));
      c.width = Math.round(bmp.width * k);
      c.height = Math.round(bmp.height * k);
      c.getContext("2d").drawImage(bmp, 0, 0, c.width, c.height);
      return new Promise(function (ok, no) {
        c.toBlob(function (b) { b ? ok(b) : no(new Error("Could not read that image.")); }, "image/png");
      });
    });
  }

  function show(name) {
    main.replaceChildren();
    Array.prototype.forEach.call(nav.children, function (b) { b.className = b.textContent === name ? "on" : ""; });
    tabs[name]();
  }

  Object.keys(tabs).forEach(function (name) {
    var b = el("button", "", name);
    b.onclick = function () { show(name); };
    nav.append(b);
  });
  show("Scan image");
})();
