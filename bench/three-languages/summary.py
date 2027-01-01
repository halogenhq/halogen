"""python3 summary.py run-2/results.json ...: the median of the rounds, with the lowest and the highest round."""
import json, statistics as st, sys
for path in sys.argv[1:]:
    r = json.load(open(path)); print('\n#', path, r['machine']['cpu'], 'errors:', r['errors'])
    turns = [t for t in r['turns']]
    modes = list(dict.fromkeys(t['mode'] for t in turns))
    def span(v, d=1): return f'{st.median(v):.{d}f} ({min(v):.{d}f}-{max(v):.{d}f})'
    for page in ('list', 'edit'):
        for load in ('one', 'many'):
            print(f'\n{page}, {load}\nmode | p50 | p95 | p99 | max | req/s | app CPU ms | DB CPU ms | requests | bad')
            for m in modes:
                L = [l for t in turns if t['mode'] == m for l in t['loads'] if (l['page'], l['load']) == (page, load)]
                print(m, '|', ' | '.join(span([l[k] for l in L], 1) for k in ('med', 'p(95)', 'p(99)', 'max', 'per_second', 'app_cpu_ms', 'database_cpu_ms')), '|', sum(l['requests'] for l in L), '|', sum(l['bad'] for l in L))
    print('\nmemory MB: rest | under 16 users, peak | after\n')
    for m in modes:
        T = [t for t in turns if t['mode'] == m]
        print(m, '|', span([t['memory_rest']['total_mb'] for t in T], 0), '|', span([max(l['memory_mb']['peak'] for l in t['loads']) for t in T], 0), '|', span([t['memory_after']['total_mb'] for t in T], 0), '|', T[0]['memory_rest']['by_process'])
    print('\nstart ms: first answer of /up | first login page')
    for m in r['starts']:
        print(m, '|', span([s[0] for s in r['starts'][m]], 0), '|', span([s[1] for s in r['starts'][m]], 0))
    print('\n', json.dumps(r['builds'])); print(json.dumps(r['sizes'])); print(json.dumps(r.get('opcache')))
