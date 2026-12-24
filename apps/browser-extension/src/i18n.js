'use strict';
// Only the two extension documents load the full catalog. The background page
// and worker only need the menu caption and language selection.
globalThis.LiquidI18n = (() => {
  const menu = {
    es:'Descargar con Liquid…', en:'Download with Liquid…', 'pt-BR':'Baixar com o Liquid…',
    fr:'Télécharger avec Liquid…', de:'Mit Liquid herunterladen…', it:'Scarica con Liquid…',
    ja:'Liquid でダウンロード…', ko:'Liquid로 다운로드…', 'zh-Hans':'使用 Liquid 下载…',
    ar:'تنزيل عبر Liquid…'
  };
  function language(code) {
    const parts = String(code).toLowerCase().replaceAll('_','-').split('-');
    const base = parts[0];
    if (base === 'pt') return 'pt-BR';
    if (base === 'zh' && (parts[1] === 'hans' || !parts[1] || ['cn','sg'].includes(parts[1]))) return 'zh-Hans';
    return Object.hasOwn(menu,base) ? base : 'en';
  }
  const menuTitle = code => menu[language(code)];

  function translator(code) {
    const lang = language(code);
    const catalog = LiquidMessages[lang];
    const numbers = new Intl.NumberFormat(lang);
    function format(key, values={}) {
      if (!Object.hasOwn(catalog,key)) return catalog.invalid_response;
      let valid = true;
      const text = catalog[key].replace(/\{([a-z_]+)\}/g, (_,name) => {
        const value = values[name];
        // URL origins and IDs retain their literal spelling in every locale.
        // Isolate substitutions so page text cannot reorder the surrounding UI.
        if (name === 'origin' || name === 'job') {
          if (typeof value === 'string' && value.length <= 8192) {
            return '\u2066'+value.replace(/[\u0000-\u001f\u007f-\u009f\u061c\u200e\u200f\u2028-\u202e\u2066-\u2069]/gu,'�')+'\u2069';
          }
        } else if (Number.isSafeInteger(value) && value >= 0) {
          return '\u2068'+numbers.format(value)+'\u2069';
        }
        valid = false;
        return '';
      });
      return valid ? text : catalog.invalid_response;
    }
    return {lang,dir:lang==='ar'?'rtl':'ltr',format};
  }

  // Keep the active form, selection and permission gesture intact on a
  // language change. No user-provided values go in data attributes or HTML.
  function bind(api, doc, events=globalThis) {
    let current;
    const bindings = new WeakMap();
    function write(node, key, values) {
      if (!key) {
        bindings.delete(node);
        node.textContent = '';
      } else {
        bindings.set(node,{key,values});
        node.textContent = current.format(key,values);
      }
      return node;
    }
    function update() {
      const lang = language(api.i18n.getUILanguage());
      if (current?.lang===lang) return;
      current = translator(lang);
      doc.documentElement.lang = lang;
      doc.documentElement.dir = current.dir;
      for (const node of doc.querySelectorAll('*')) {
        const spec = bindings.get(node);
        if (spec) write(node,spec.key,spec.values);
        else if (node.dataset?.i18n) write(node,node.dataset.i18n);
      }
    }
    update();
    events.addEventListener('languagechange',update);
    return write;
  }
  return Object.freeze({language,menuTitle,translator,bind});
})();
