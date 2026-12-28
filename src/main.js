const $ = (s, r = document) => r.querySelector(s);
const $$ = (s, r = document) => Array.from(r.querySelectorAll(s));
const store = {
  get(k, d) { try { const v = JSON.parse(localStorage.getItem('tool:' + k)); return v === null || v === undefined ? d : v; } catch (e) { return d; } },
  set(k, v) { try { localStorage.setItem('tool:' + k, JSON.stringify(v)); } catch (e) {} }
};
const fmt = (n, d = 0) => Number(n || 0).toLocaleString('vi-VN', { maximumFractionDigits: d });
const vnd = (n) => fmt(Math.round(Number(n) || 0)) + '₫';
const esc = (s) => String(s).replace(/[&<>"']/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' }[c]));
let __toastTimer;
function toast(msg) {
  const t = $('#toast'); if (!t) return;
  t.textContent = msg; t.classList.add('show');
  clearTimeout(__toastTimer); __toastTimer = setTimeout(() => t.classList.remove('show'), 2200);
}
function download(name, content, type = 'text/plain') {
  const b = content instanceof Blob ? content : new Blob([content], { type: type + ';charset=utf-8' });
  const a = document.createElement('a'); a.href = URL.createObjectURL(b); a.download = name; a.click();
  setTimeout(() => URL.revokeObjectURL(a.href), 1500);
}
async function copy(text) {
  try { await navigator.clipboard.writeText(text); toast('Đã copy!'); }
  catch (e) { toast('Không copy tự động được — hãy bôi đen và copy thủ công'); }
}

// ---------- logic của tool ----------
const ids = ['total', 'people', 'tip', 'extra', 'round'];
function calc() {
  const total = Math.max(0, Number($('#total').value) || 0);
  const people = Math.max(1, Math.floor(Number($('#people').value) || 1));
  const tip = Math.max(0, Number($('#tip').value) || 0);
  const extra = Math.max(0, Number($('#extra').value) || 0);
  const tipMoney = total * tip / 100;
  const grand = total + tipMoney + extra;
  let each = grand / people;
  if ($('#round').checked) each = Math.ceil(each / 1000) * 1000;
  $('#each').textContent = vnd(each);
  $('#detail').textContent = 'Tổng phải trả: ' + vnd(grand) + ' · ' + people + ' người · tip ' + vnd(tipMoney) + (extra ? ' · phụ phí ' + vnd(extra) : '');
  $('#btn-copy').onclick = () => copy('Tổng bill: ' + vnd(grand) + ' chia ' + people + ' người → mỗi người ' + vnd(each));
}
ids.forEach((id) => $('#' + id).addEventListener('input', calc));
$('#round').addEventListener('change', calc);
calc();
