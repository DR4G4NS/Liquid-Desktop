'use strict';
const fs = require('node:fs'), path = require('node:path');
const identity = require('./development-identity.json');
const [target, output] = process.argv.slice(2);
if (!['chromium','firefox'].includes(target) || !output || process.argv.length !== 4) {
  throw new Error('Usage: node build.cjs firefox|chromium NEW_OUTPUT_DIRECTORY');
}
const manifest = {manifest_version:3,version:require('./package.json').version,name:'Liquid — Link review (development)',
  icons: {16:'liquid-16.png', 32:'liquid-32.png', 48:'liquid-48.png', 128:'liquid-128.png'},
  permissions:['nativeMessaging','storage','contextMenus','activeTab','scripting','alarms'],incognito:'not_allowed',
  optional_permissions:['downloads','webRequest'],optional_host_permissions:['http://*/*','https://*/*'],
  action:{default_title:'Liquid',default_popup:'popup.html'}};
if (target === 'chromium') {
  // Chromium enables its webRequest loader when the extension loads. Site access
  // and the downloads API remain optional, and capture starts without a rule.
  manifest.permissions.push('webRequest');
  manifest.optional_permissions = ['downloads'];
  manifest.background = {service_worker:'worker.js'};
  manifest.key = identity.chromium_key;
} else {
  manifest.background = {scripts:['i18n.js','core.js','transport.js','context.js','page-scan.js','auto-policy.js','auto-capture.js','auto-permissions.js','background.js','auto-background.js']};
  manifest.browser_specific_settings = {gecko:{id:identity.firefox_addon_id,strict_min_version:'140.0',
    data_collection_permissions:{required:['none']}}};
}
fs.mkdirSync(output,{mode:0o700});
try {
  // Chromium needs raster icons. Reuse the exact PNGs in our application
  // icon instead of a second asset bundle or an external image converter.
  const ico = fs.readFileSync(path.join(__dirname,'../../design/liquid.ico'));
  for (const [size, name] of Object.entries(manifest.icons)) {
    let png;
    for (let i = 0; i < ico.readUInt16LE(4); i++) {
      const entry = 6 + i * 16;
      if (ico[entry] !== Number(size) || ico[entry + 1] !== Number(size)) continue;
      const start = ico.readUInt32LE(entry + 12);
      png = ico.subarray(start, start + ico.readUInt32LE(entry + 8));
      break;
    }
    if (!png || png.readUInt32BE(0) !== 0x89504e47) throw new Error('Missing Liquid PNG ' + size);
    fs.writeFileSync(path.join(output, name),png,{flag:'wx'});
  }
  manifest.action.default_icon = manifest.icons;
  for (const name of ['i18n.js','messages.js','core.js','transport.js','context.js','page-scan.js','auto-policy.js','auto-capture.js','auto-permissions.js','background.js','auto-background.js','popup.js','popup.css','popup.html','auto.html','auto-settings.js',
    ...(target === 'chromium' ? ['worker.js'] : [])]) {
    const text = fs.readFileSync(path.join(__dirname,'src',name),'utf8').replace(/\r\n/g,'\n');
    fs.writeFileSync(path.join(output,name),text,{flag:'wx'});
  }
  fs.writeFileSync(path.join(output,'manifest.json'),JSON.stringify(manifest,null,2)+'\n',{flag:'wx'});
} catch (error) {
  fs.rmSync(output,{recursive:true,force:true});
  throw error;
}
