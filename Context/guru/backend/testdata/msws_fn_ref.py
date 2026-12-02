"""Independent pure-Python reference for the msws functions added by lane K1 (Dec 2026): PREV, LastValue, Alert, Black, White, MP, Wilders, Tema,
Month, ValueWhen, Peak, Trough, Zig and the variable-period HHV/LLV. Writes msws_fn_ref.txt (bars + one reference column per formula, formulas in the
header row of msws_fn_formulas.txt); the Rust unit test msws::tests::functions_match_the_python_reference evaluates the same formulas and compares.
Readings (labelled): PREV reads 0 until the formula has a defined value; If() takes the chosen branch only; LastValue is the value on the bar itself (as-of);
Alert(x,n) = x true on any of the last n bars including the current one; Black = C<O, White = C>O; a peak/trough is confirmed on the first bar that
reverses by at least pct percent from the running extreme and is reported from that bar on; Zig on the bar being evaluated is the series itself;
a variable look-back is truncated to whole bars. Run: python3 -I msws_fn_ref.py"""
import math, os
N = 700
seed = 12345
def rnd():
    global seed
    seed = (seed * 1103515245 + 12345) % 2147483648
    return seed / 2147483648.0
bars = []; c = 100.0
for i in range(N):
    o = c * (1 + (rnd() - 0.5) * 0.02)
    c = o * (1 + (rnd() - 0.5) * 0.06)
    h = max(o, c) * (1 + rnd() * 0.015); l = min(o, c) * (1 - rnd() * 0.015)
    y = 2001 + i // 252; m = 1 + (i % 252) // 21; d = 1 + i % 21
    bars.append((f"{y:04d}-{m:02d}-{d:02d}", o, h, l, c, 1000 + 500 * rnd()))
D = [b[0] for b in bars]; O = [b[1] for b in bars]; H = [b[2] for b in bars]; L = [b[3] for b in bars]; C = [b[4] for b in bars]
nan = float('nan')
def sma(v, n): return [nan if i + 1 < n else sum(v[i + 1 - n:i + 1]) / n for i in range(len(v))]
def ema(v, n):  # the msws convention (see msws.rs): seeded on the first defined value, alpha 2/(n+1), shown from the n-th defined bar
    out = [nan] * len(v); first = None; prev = nan
    for i, x in enumerate(v):
        if x != x: continue
        if first is None: first = i; prev = x
        else: prev = prev + 2.0 / (n + 1) * (x - prev)
        if i + 1 >= first + n: out[i] = prev
    return out
def wilders(v, n):
    out = [nan] * len(v); idx = [i for i, x in enumerate(v) if x == x]
    if len(idx) < n: return out
    s = idx[n - 1]; prev = sum(v[j] for j in idx[:n]) / n; out[s] = prev
    for i in range(s + 1, len(v)): prev = prev + (v[i] - prev) / n; out[i] = prev
    return out
def stdev(v, n): return [nan if i + 1 < n else math.sqrt(sum((x - sum(v[i + 1 - n:i + 1]) / n) ** 2 for x in v[i + 1 - n:i + 1]) / n) for i in range(len(v))]
def hhv(v, n): return [nan if i + 1 < n else max(v[i + 1 - n:i + 1]) for i in range(len(v))]
def llv(v, n): return [nan if i + 1 < n else min(v[i + 1 - n:i + 1]) for i in range(len(v))]
def ref(v, k): return [nan if i < k else v[i - k] for i in range(len(v))]
def pivots_asof(v, pct, want):
    """confirmed peaks / troughs, written as a leg scan: the running extreme of the current leg and the confirmation test"""
    q = pct / 100.0; ev = []; hi = lo = v[0]; mode = None
    for t in range(1, len(v)):
        x = v[t]
        if mode is None:
            hi = max(hi, x); lo = min(lo, x)
            if x <= hi * (1 - q): ev.append(('peak', t, hi)); mode = 'down'; lo = x
            elif x >= lo * (1 + q): ev.append(('trough', t, lo)); mode = 'up'; hi = x
        elif mode == 'up':
            if x > hi: hi = x
            elif x <= hi * (1 - q): ev.append(('peak', t, hi)); mode = 'down'; lo = x
        else:
            if x < lo: lo = x
            elif x >= lo * (1 + q): ev.append(('trough', t, lo)); mode = 'up'; hi = x
    return ev
def nth(ev, kind, n):
    out = []
    for t in range(len(C)):
        got = [e[2] for e in ev if e[0] == kind and e[1] <= t]
        out.append(got[-n] if len(got) >= n else nan)
    return out
cols = {}; F = {}
def add(name, formula, vals): F[name] = formula; cols[name] = vals
up = [nan] + [1.0 if C[i] > C[i - 1] else 0.0 for i in range(1, N)]
def alert(i, n):
    if i + 1 < n: return nan
    w = up[i - n + 1:i + 1]
    return 1.0 if any(x == 1.0 for x in w) else (0.0 if all(x == x for x in w) else nan)
add('alert5', 'Alert(C>Ref(C,-1),5)', [alert(i, 5) for i in range(N)])
add('black', 'Black()', [1.0 if C[i] < O[i] else 0.0 for i in range(N)])
add('white', 'White()', [1.0 if C[i] > O[i] else 0.0 for i in range(N)])
mp = [(H[i] + L[i]) / 2 for i in range(N)]
add('mp', 'MP()', mp)
add('wilders_mp13', 'Wilders(MP(),13)', wilders(mp, 13))
e1 = ema(C, 10); e2 = ema(e1, 10); e3 = ema(e2, 10)
add('tema10', 'Tema(C,10)', [3 * e1[i] - 3 * e2[i] + e3[i] for i in range(N)])
add('month', 'Month()', [float(int(d[5:7])) for d in D])
hh = hhv(H, 10); trig = [nan] + [1.0 if H[i] > hh[i - 1] else 0.0 for i in range(1, N)]
trig = [nan] + [1.0 if (hh[i - 1] == hh[i - 1] and H[i] > hh[i - 1]) else 0.0 for i in range(1, N)]
def valuewhen(k):
    hits = []; out = []
    for i in range(N):
        if trig[i] == 1.0: hits.append(C[i])
        out.append(hits[-k] if len(hits) >= k else nan)
    return out
add('valuewhen2', 'ValueWhen(2,H>Ref(HHV(H,10),-1),C)', valuewhen(2))
ev = pivots_asof(C, 6.0, None)
add('peak1', 'Peak(1,C,6)', nth(ev, 'peak', 1)); add('peak2', 'Peak(2,C,6)', nth(ev, 'peak', 2))
add('trough1', 'Trough(1,C,6)', nth(ev, 'trough', 1))
add('zig', 'Zig(C,6,%)', list(C))
add('lastvalue', 'LastValue(C-Ref(C,-1))', [nan] + [C[i] - C[i - 1] for i in range(1, N)])
# variable look-back, as in the Dynamic Break-out System: the period is an array
per = [nan if m != m else m for m in [nan if i + 1 < 5 else min(max(sum(C[i - 4:i + 1]) / 5 / C[i] * 20.0, 5.0), 30.0) for i in range(N)]]
def varwin(v, f): return [nan if per[i] != per[i] or int(per[i]) < 1 or i + 1 < int(per[i]) else f(v[i + 1 - int(per[i]):i + 1]) for i in range(N)]
add('hhv_var', 'HHV(H,Min(Max(Mov(C,5,S)/C*20,5),30))', varwin(H, max))
add('llv_var', 'LLV(L,Min(Max(Mov(C,5,S)/C*20,5),30))', varwin(L, min))
# PREV, the printed DBS-LookBack (Dynamic Break-out System): X:=Stdev(C,30);Y:=Ref(X,-1);Z:=1+((X-Y)/X);If(Cum(1)=1,20,Min(Max(PREV*Z,20),60))
X = stdev(C, 30); Y = ref(X, 1); out = []; prev = 0.0
for i in range(N):
    z = 1 + (X[i] - Y[i]) / X[i] if (X[i] == X[i] and Y[i] == Y[i]) else nan
    if i == 0: v = 20.0
    elif z != z: v = nan
    else: v = min(max(prev * z, 20.0), 60.0)
    out.append(v); prev = v if v == v else 0.0
add('dbs_lookback', 'X:=Stdev(C,30);Y:=Ref(X,-1);Z:=1+((X-Y)/X);If(Cum(1)=1,20,Min(Max(PREV*Z,20),60))', out)
# BaseC (Base Channel System): If(Cum(1)<=31,1,(((Stdev(C,30)-Ref(Stdev(C,30),-1))/Stdev(C,30))+1)*PREV)
out = []; prev = 0.0
for i in range(N):
    if i + 1 <= 31: v = 1.0
    else:
        s0 = X[i]; s1 = X[i - 1]
        v = ((s0 - s1) / s0 + 1) * prev if (s0 == s0 and s1 == s1) else nan
    out.append(v); prev = v if v == v else 0.0
add('basec', 'If(Cum(1)<=31,1,(((Stdev(C,30)-Ref(Stdev(C,30),-1))/Stdev(C,30))+1)*PREV)', out)
# the +PREV-PREV idiom is the identity
add('idiom', 'Mov(C,5,S)+PREV-PREV', sma(C, 5))
# S1 of Automatic Support (PREVIOUS with an undefined condition at the start)
LLV9 = llv(L, 9); R4 = ref(L, 4); out = []; prev = 0.0
for i in range(N):
    cond = (R4[i] == LLV9[i]) if (R4[i] == R4[i] and LLV9[i] == LLV9[i]) else None
    v = nan if cond is None else (R4[i] if cond else prev)
    out.append(v); prev = v if v == v else 0.0
add('s1', 'IF(Ref(LOW,-4)=LLV(LOW,9),Ref(LOW,-4),PREVIOUS)', out)
here = os.path.dirname(os.path.abspath(__file__))
names = list(cols)
with open(os.path.join(here, 'msws_fn_ref.txt'), 'w') as f:
    f.write('date,o,h,l,c,v,' + ','.join(names) + '\n')
    for i in range(N):
        f.write(','.join([D[i]] + [repr(x) for x in bars[i][1:]] + ['' if cols[n][i] != cols[n][i] else repr(cols[n][i]) for n in names]) + '\n')
with open(os.path.join(here, 'msws_fn_formulas.txt'), 'w') as f:
    for n in names: f.write(f'{n}\t{F[n]}\n')
print('wrote', len(names), 'reference columns,', N, 'bars')
