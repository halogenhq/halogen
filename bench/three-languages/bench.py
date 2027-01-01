#!/usr/bin/env python3
"""The Forge at one commit in Rust, Go and PHP: builds, sizes, starts, memory, and the time of a list and an edit page."""
import base64, hashlib, hmac, http.client, json, os, re, shutil, signal, statistics, struct, subprocess, sys, time, traceback
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parent.parent
OUT, TMP = HERE / 'out', Path(os.environ.get('RUNNER_TEMP', '/tmp')) / 'bench'
STARTED = int(os.environ.get('JOB_STARTED', time.time()))
RUST, GO, PHP = ROOT / 'rust/examples/demo', ROOT / 'go/examples/demo', ROOT / 'php/examples/demo'
OCTANE = ROOT / 'php/examples/demo-octane'
WORKERS, USERS = 8, 16
MODES = ['rust', 'go', 'fpm', 'octane']
EMAIL, SECRET = 'test@example.com', 'KRUGKICGN5ZGOZJ2EBGGS3TIEBKHEYLO'
results = {'errors': [], 'builds': {}, 'sizes': {}, 'starts': {}, 'probe': {}, 'turns': []}


def elapsed():
    return time.time() - STARTED


def say(*words):
    print(f'[{elapsed() / 60:5.1f} min]', *words, flush=True)


def save():
    (OUT / 'results.json').write_text(json.dumps(results, indent=1))


def sh(*command, cwd=ROOT, env=None, check=True, quiet=False):
    done = subprocess.run([str(c) for c in command], cwd=cwd, env=env, text=True, stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
    if done.returncode and check:
        print(done.stdout[-6000:], flush=True)
        raise RuntimeError(f'{" ".join(map(str, command))} exited with {done.returncode}')
    if not quiet and done.returncode:
        print(done.stdout[-3000:], flush=True)
    return done.stdout


def timed(*command, **options):
    started = time.monotonic()
    sh(*command, **options)
    return round(time.monotonic() - started, 2)


def guarded(name, work, *args):
    try:
        return work(*args)
    except Exception as error:
        results['errors'].append(f'{name}: {error}')
        say('FAILED', name, error)
        traceback.print_exc()
    finally:
        save()


# ---------------------------------------------------------------- the machine

def cores():
    """One physical core for the application, the other for the database and the load, where the machine tells them apart."""
    of = {}
    for line in sh('lscpu', '-p=CPU,CORE').splitlines():
        if not line.startswith('#'):
            cpu, core = line.split(',')
            of.setdefault(core, []).append(cpu)
    groups = list(of.values())
    cpus = [cpu for group in groups for cpu in group]
    half = len(cpus) // 2
    return ','.join(cpus[:half]), ','.join(cpus[half:])


APP_CPUS, LOAD_CPUS = cores()


def machine():
    facts = {
        'cpu': re.search(r'Model name:\s*(.*)', sh('lscpu')).group(1), 'cpus': os.cpu_count(), 'topology': sh('lscpu', '-p=CPU,CORE,SOCKET').splitlines()[-4:],
        'memory_mb': int(re.search(r'MemTotal:\s*(\d+)', Path('/proc/meminfo').read_text()).group(1)) // 1024,
        'os': re.search(r'PRETTY_NAME="(.*)"', Path('/etc/os-release').read_text()).group(1), 'kernel': os.uname().release,
        'app_cpus': APP_CPUS, 'load_cpus': LOAD_CPUS, 'workers': WORKERS, 'users': USERS,
        'commit': '9927acad25eba2440383a7f7fa186bd803a88f00', 'tag': 'v0.10.1',
        'rustc': sh('rustc', '-V', cwd=ROOT / 'rust').strip(), 'go': sh('go', 'version', cwd=GO).strip(), 'php': sh('php', '-v').splitlines()[0],
        'php_fpm': sh('php-fpm8.6', '-v').splitlines()[0], 'frankenphp': sh('frankenphp', 'version').strip(), 'nginx': sh('nginx', '-v').strip(),
        'composer': sh('composer', '--version').splitlines()[0], 'k6': sh('k6', 'version').strip(),
        'laravel_rust': re.search(r'name = "laravel-rust"\nversion = "(.*)"', (ROOT / 'rust/Cargo.lock').read_text()).group(1),
        'laravel_go': re.search(r'go\.laravel\.com (v\S+)', (GO / 'go.mod').read_text()).group(1),
    }
    for package in json.loads((PHP / 'composer.lock').read_text())['packages']:
        if package['name'] == 'laravel/framework':
            facts['laravel_php'] = package['version']
    results['machine'] = facts
    say(json.dumps(facts, indent=1))


# ---------------------------------------------------------------- the database

def psql(sql, database='postgres'):
    done = subprocess.run(['docker', 'exec', '-i', 'pg', 'psql', '-U', 'postgres', '-d', database, '-At', '-v', 'ON_ERROR_STOP=1'],
                          input=sql, text=True, capture_output=True)
    if done.returncode:
        raise RuntimeError(f'psql: {done.stderr[-2000:]}')
    return done.stdout.strip()


def database():
    sh('docker', 'run', '-d', '--name', 'pg', '--network', 'host', '--cpuset-cpus', LOAD_CPUS, '--shm-size', '256m', '-e', 'POSTGRES_PASSWORD=password',
       'postgres:19', '-c', 'shared_preload_libraries=pg_stat_statements', '-c', 'listen_addresses=127.0.0.1')
    for _ in range(120):
        # The image serves a socket alone while it prepares its directory.
        if subprocess.run(['docker', 'exec', 'pg', 'pg_isready', '-h', '127.0.0.1', '-U', 'postgres'], capture_output=True).returncode == 0:
            break
        time.sleep(0.5)
    psql("create extension pg_stat_statements;\nalter system set pg_stat_statements.track = 'none';\nselect pg_reload_conf();")
    for name in ('forge_rust', 'forge_go', 'forge_php'):
        psql(f'create database {name}')
        psql('create extension if not exists unaccent', name)
    results['machine']['postgres'] = psql('select version()')
    pid = sh('docker', 'inspect', '-f', '{{.State.Pid}}', 'pg').strip()
    return Path('/sys/fs/cgroup' + Path(f'/proc/{pid}/cgroup').read_text().strip().split('::')[1]) / 'cpu.stat'


def database_cpu(stat):
    return int(re.search(r'usage_usec (\d+)', stat.read_text()).group(1)) / 1e6


# ---------------------------------------------------------------- the applications

KEY = 'base64:' + base64.b64encode(b'f' * 32).decode()
COMMON = {
    **os.environ, 'APP_NAME': 'The Forge', 'APP_ENV': 'production', 'APP_DEBUG': 'false', 'APP_URL': 'http://localhost:8001', 'APP_KEY': KEY,
    'LOG_CHANNEL': 'stderr', 'LOG_LEVEL': 'error', 'SESSION_DRIVER': 'database', 'SESSION_LIFETIME': '120', 'CACHE_STORE': 'database',
    'QUEUE_CONNECTION': 'database', 'DB_QUEUE_RETRY_AFTER': '1860', 'MAIL_MAILER': 'log', 'BROADCAST_CONNECTION': 'log', 'FILESYSTEM_DISK': 'local',
    'INERTIA_SSR': 'false', 'INERTIA_SSR_ENABLED': 'false', 'BCRYPT_ROUNDS': '12', 'PERMISSION_TEAMS': 'true', 'FORGE_RENDERER': 'react',
}


def url(name):
    return f'postgres://postgres:password@127.0.0.1:5432/{name}'


def environment(mode):
    if mode == 'rust':
        return {**COMMON, 'DB_CONNECTION': 'postgres', 'DATABASE_URL': url('forge_rust'), 'DB_MAX_CONNECTIONS': str(WORKERS)}
    if mode == 'go':
        return {**COMMON, 'DATABASE_URL': url('forge_go'), 'DB_MAX_CONNECTIONS': str(WORKERS)}
    return {**COMMON, 'DB_CONNECTION': 'pgsql', 'DB_URL': url('forge_php'),
            'PHP_INI_SCAN_DIR': f':{HERE / "php"}' + (f':{HERE / "php-jit"}' if mode.endswith('-jit') else '')}


def database_of(mode):
    return {'rust': 'forge_rust', 'go': 'forge_go'}.get(mode, 'forge_php')


# What a reader would ask PHP to try: its JIT, and half the workers.
VARIANTS = ['fpm-jit', 'octane-jit', 'fpm-4', 'octane-4']
DIRECTORY = {'rust': RUST, 'go': GO, 'fpm': PHP, 'octane': OCTANE, 'fpm-jit': PHP, 'fpm-4': PHP, 'octane-jit': OCTANE, 'octane-4': OCTANE}


def workers(mode):
    return 4 if mode.endswith('-4') else WORKERS


def base(mode):
    return mode.split('-')[0]

BINARY = {'rust': ROOT / 'rust/target/release/halogen-demo', 'go': GO / 'forge'}


def configured(name, mode):
    text = (HERE / name).read_text()
    for key, value in {'out': OUT, 'tmp': TMP, 'app': PHP, 'workers': workers(mode)}.items():
        text = text.replace('{' + key + '}', str(value))
    path = TMP / name
    path.write_text(text)
    return path


def commands(mode):
    if mode in BINARY:
        return [[BINARY[mode], 'serve', '--port=8001']]
    if base(mode) == 'fpm':
        return [['php-fpm8.6', '--nodaemonize', '--fpm-config', configured('php-fpm.conf', mode)], ['nginx', '-p', TMP, '-c', configured('nginx.conf', mode), '-g', 'daemon off;']]
    return [['php', 'artisan', 'octane:start', '--server=frankenphp', '--host=127.0.0.1', '--port=8001', f'--workers={workers(mode)}', '--log-level=error']]


class Server:
    def __init__(self, mode):
        self.mode = mode
        self.log = open(OUT / f'server-{mode}.log', 'ab')
        started = time.monotonic()
        self.processes = [subprocess.Popen(['taskset', '-c', APP_CPUS, *map(str, command)], cwd=DIRECTORY[mode], env=environment(mode),
                                           stdout=self.log, stderr=self.log, stdin=subprocess.DEVNULL, start_new_session=True) for command in commands(mode)]
        try:
            self.wait('/up', started)
            self.ready_ms = round((time.monotonic() - started) * 1000, 1)
            self.wait('/admin/login', started)
            self.first_page_ms = round((time.monotonic() - started) * 1000, 1)
        except Exception:
            self.stop()
            raise

    def wait(self, path, started):
        status = None
        while time.monotonic() - started < 60:
            try:
                status = request('GET', path)[0]
                if status == 200:
                    return
            except OSError:
                pass
            time.sleep(0.002)
        raise RuntimeError(f'{self.mode} never answered {path}: {status}')

    def stats(self):
        """The fields of /proc/<pid>/stat after the name, for each process of the server's sessions."""
        leaders, found = {p.pid for p in self.processes}, {}
        for entry in os.listdir('/proc'):
            if entry.isdigit():
                try:
                    fields = Path(f'/proc/{entry}/stat').read_text().rsplit(')', 1)[1].split()
                except OSError:
                    continue
                if int(fields[3]) in leaders and fields[0] != 'Z':
                    found[int(entry)] = fields
        return found

    def memory(self):
        """PSS, in which a page that processes share counts once over all of them."""
        pss = {}
        for pid in self.stats():
            try:
                text = Path(f'/proc/{pid}/smaps_rollup').read_text()
                name = Path(f'/proc/{pid}/comm').read_text().strip()
            except OSError:
                continue
            pss[name] = pss.get(name, 0) + int(re.search(r'^Pss:\s+(\d+)', text, re.M).group(1)) / 1024
        return {'total_mb': round(sum(pss.values()), 1), 'by_process': {k: round(v, 1) for k, v in pss.items()}, 'processes': len(self.stats())}

    def cpu(self):
        ticks = os.sysconf('SC_CLK_TCK')
        return sum(sum(int(f) for f in fields[11:15]) for fields in self.stats().values()) / ticks

    def stop(self):
        for sign, patience in ((signal.SIGTERM, 15), (signal.SIGKILL, 5)):
            for process in self.processes:
                try:
                    os.killpg(process.pid, sign)
                except ProcessLookupError:
                    pass
            until = time.monotonic() + patience
            while time.monotonic() < until and (any(p.poll() is None for p in self.processes) or self.stats()):
                time.sleep(0.1)
            if not self.stats():
                break
        self.log.close()
        time.sleep(0.5)


def request(method, path, headers=None, body=None):
    connection = http.client.HTTPConnection('127.0.0.1', 8001, timeout=30)
    try:
        connection.request(method, path, body=None if body is None else json.dumps(body), headers={
            'Host': 'localhost:8001', 'Accept': 'text/html, application/xhtml+xml', 'Accept-Encoding': 'identity', 'Sec-Fetch-Site': 'same-origin',
            'Origin': 'http://localhost:8001', **({'Content-Type': 'application/json'} if body is not None else {}), **(headers or {})})
        response = connection.getresponse()
        return response.status, response.getheaders(), response.read()
    finally:
        connection.close()


class Browser:
    """One user's cookies, as a browser keeps them."""

    def __init__(self):
        self.cookies, self.version = {}, None

    def send(self, method, path, body=None, inertia=False):
        headers = {'Cookie': self.cookie()} if self.cookies else {}
        if 'XSRF-TOKEN' in self.cookies:
            headers['X-XSRF-TOKEN'] = self.cookies['XSRF-TOKEN'].replace('%3D', '=').replace('%2B', '+').replace('%2F', '/')
        if inertia:
            headers |= {'X-Inertia': 'true', 'X-Inertia-Version': self.version, 'X-Requested-With': 'XMLHttpRequest'}
        status, answered, content = request(method, path, headers, body)
        for name, value in answered:
            if name.lower() == 'set-cookie':
                key, _, kept = value.split(';', 1)[0].partition('=')
                self.cookies[key] = kept
        return status, {name.lower(): value for name, value in answered}, content

    def cookie(self):
        return '; '.join(f'{k}={v}' for k, v in self.cookies.items())

    def open(self, path):
        """A first visit, past its redirects."""
        for _ in range(6):
            status, headers, content = self.send('GET', path)
            if status in (301, 302, 303, 307):
                path = re.sub(r'^https?://[^/]+', '', headers['location'])
                continue
            break
        page = re.search(rb'<script[^>]*data-page="app"[^>]*>(.*?)</script>', content, re.S)
        if status != 200 or not page:
            raise RuntimeError(f'{path} answered {status}: {content[:400]!r}')
        page = json.loads(page.group(1))
        self.version = page['version']
        return path, page


def code(secret):
    key = base64.b32decode(secret)
    digest = hmac.new(key, struct.pack('>Q', int(time.time()) // 30), hashlib.sha1).digest()
    at = digest[-1] & 15
    return f'{(struct.unpack(">I", digest[at:at + 4])[0] & 0x7FFFFFFF) % 1_000_000:06d}'


def log_in(mode):
    # A code passes once and the logins are throttled, so each login starts from neither.
    psql(f"update users set app_authentication_last_step = null where email = '{EMAIL}'; delete from cache;", database_of(mode))
    browser = Browser()
    browser.open('/admin/login')
    status, headers, content = browser.send('POST', '/admin/login', {'email': EMAIL, 'password': 'password', 'remember': False})
    if not headers.get('location', '').endswith('/challenge'):
        raise RuntimeError(f'{mode} login answered {status} {headers.get("location")} {content[:300]!r}')
    status, headers, content = browser.send('POST', '/admin/multi-factor-authentication/challenge', {'provider': 'app', 'code': code(SECRET)})
    path, page = browser.open('/admin/forge')
    if page['component'] != 'Halogen/Dashboard':
        raise RuntimeError(f'{mode} challenge answered {status} {headers.get("location")} and opened {page["component"]}')
    return browser


# ---------------------------------------------------------------- the steps

def install():
    say('downloads, which no time below counts')
    sh('cargo', 'fetch', '--locked', cwd=ROOT / 'rust')
    sh('go', 'mod', 'download', cwd=GO)
    shutil.copytree(PHP, OCTANE, symlinks=True)
    sh('composer', 'install', '--no-dev', '--optimize-autoloader', '--no-interaction', '--no-progress', cwd=PHP, env=composer('fpm'))
    # Octane is a development package of The Forge's, which its deployment would require.
    path = OCTANE / 'composer.json'
    manifest = json.loads(path.read_text())
    manifest['require']['laravel/octane'] = manifest['require-dev'].pop('laravel/octane')
    path.write_text(json.dumps(manifest, indent=4))
    sh('composer', 'update', 'laravel/octane', '--no-dev', '--optimize-autoloader', '--no-interaction', '--no-progress', cwd=OCTANE, env=composer('octane'))
    for package in json.loads((OCTANE / 'composer.lock').read_text())['packages']:
        if package['name'] == 'laravel/octane':
            results['machine']['octane'] = package['version']


def composer(mode):
    # Copies of Halogen and its plugins as their archives hold them, in place of links to the repository.
    return {**environment(mode), 'COMPOSER_MIRROR_PATH_REPOS': '1', 'COMPOSER_NO_AUDIT': '1'}


def build_rust():
    results['builds']['rust_clean_s'] = timed('cargo', 'build', '--release', '--locked', '-p', 'halogen-demo', cwd=ROOT / 'rust')
    say('rust', results['builds'])


def build_go():
    took = []
    for at in range(1):
        cache = TMP / f'gocache-{at}'
        took.append(timed('go', 'build', '-o', 'forge', '.', cwd=GO, env={**os.environ, 'GOCACHE': str(cache)}))
    results['builds']['go_clean_s'] = took
    say('go', took)


def php_release(mode):
    directory = DIRECTORY[mode]
    shutil.rmtree(directory / 'vendor', ignore_errors=True)
    shutil.rmtree(directory / 'public/vendor', ignore_errors=True)
    for cached in (directory / 'bootstrap/cache').glob('*.php'):
        cached.unlink()
    env = composer(mode)
    return {
        'composer': timed('composer', 'install', '--no-dev', '--optimize-autoloader', '--no-interaction', '--no-progress', cwd=directory, env=env),
        'assets': timed('php', 'artisan', 'vendor:publish', '--tag=halogen-assets', '--force', cwd=directory, env=env),
        'optimize': timed('php', 'artisan', 'optimize', cwd=directory, env=env),
    }


def build_php():
    results['builds']['php_clean_s'] = [php_release('fpm') for _ in range(3)]
    php_release('octane')
    say('php', results['builds']['php_clean_s'])


def check_load():
    """k6 against a closed port, so that a fault of the script shows before the builds."""
    (TMP / 'sessions-none.json').write_text(json.dumps({'cookies': ['a=b'], 'version': 'x'}))
    out = TMP / 'k6-check.json'
    print(sh('k6', 'run', '--quiet', '--no-usage-report', HERE / 'load.js', env={**os.environ, 'SESSIONS': str(TMP / 'sessions-none.json'), 'USERS': '1', 'DURATION': '1s', 'OUT': str(out), 'PATHNAME': '/up'}, check=False)[-800:])
    metrics = json.loads(out.read_text())
    metrics['http_reqs']['values']['rate'], metrics['bad']['values']['count'], metrics['http_req_duration']['values']['p(95)'], metrics['http_req_duration']['values']['med']


def seed_one(mode, command):
    sh(*command, 'migrate:fresh', '--seed', '--force', cwd=DIRECTORY[mode], env=environment(mode))
    psql((HERE / 'grow.sql').read_text(), database_of(mode))
    psql('vacuum analyze', database_of(mode))
    counts = psql("select (select count(*) from posts) || ' posts, ' || (select count(*) from comments) || ' comments, ' || (select count(*) from users) || ' users'", database_of(mode))
    results['probe'].setdefault(mode, {})['rows'] = counts
    say('seeded', mode, counts)


def size_of(path):
    return sum(f.stat().st_size for f in Path(path).rglob('*') if f.is_file())


def sizes():
    for mode in ('rust', 'go', 'fpm'):
        target = TMP / f'deploy-{mode}'
        shutil.rmtree(target, ignore_errors=True)
        target.mkdir(parents=True)
        directory = DIRECTORY[mode]
        if mode in BINARY:
            # What the framework's deployment page puts on the server: the binary and the directories that it reads.
            shutil.copy(BINARY[mode], target)
            for name in ('public', 'resources', 'lang') if mode == 'rust' else ('public',):
                shutil.copytree(directory / name, target / name)
            stripped = TMP / f'stripped-{mode}'
            sh('strip', '-o', stripped, BINARY[mode])
            facts = {'binary': BINARY[mode].stat().st_size, 'binary_stripped': stripped.stat().st_size}
        else:
            for name in ('app', 'bootstrap', 'config', 'database', 'lang', 'plugins', 'public', 'resources', 'routes', 'themes', 'vendor'):
                shutil.copytree(directory / name, target / name, ignore=shutil.ignore_patterns('storage'))
            shutil.copy(directory / 'artisan', target)
            shutil.copy(directory / 'composer.json', target)
            facts = {'vendor': size_of(target / 'vendor'), 'vendor_halogen': size_of(target / 'vendor/halogen'), 'files': sum(1 for f in target.rglob('*') if f.is_file())}
        facts['public'] = size_of(target / 'public')
        facts['total'] = size_of(target)
        archive = TMP / f'deploy-{mode}.tar.gz'
        sh('tar', '-czf', archive, '-C', target, '.')
        facts['tar_gz'] = archive.stat().st_size
        results['sizes'][mode] = facts
    results['sizes']['frankenphp_binary'] = Path('/usr/local/bin/frankenphp').stat().st_size
    installed = sh('dpkg-query', '-W', '-f', '${Package} ${Installed-Size}\n', check=False, quiet=True)
    results['sizes']['php_packages_kb'] = {line.split()[0]: int(line.split()[1]) for line in installed.splitlines() if line.startswith('php8.6') and len(line.split()) == 2}
    say(json.dumps(results['sizes'], indent=1))


def lines():
    trees = {'rust': ['src', 'database'], 'go': ['admin', 'bootstrap', 'database', 'events', 'handlers', 'lang', 'main.go', 'models', 'policies', 'renderers', 'routes', 'services', 'stores', 'write'],
             'fpm': ['app', 'bootstrap', 'config', 'database', 'routes']}
    for mode, names in trees.items():
        text = sh('cloc', '--json', '--by-file', '--quiet', '--exclude-dir=cache,vendor,tests', '--not-match-f=_test\\.go$', *names, cwd=DIRECTORY[mode])
        (OUT / f'cloc-{mode}.json').write_text(text[text.index('{'):])
        for language in ('Rust', 'Go', 'PHP'):
            found = [f for f in json.loads(text[text.index('{'):]).values() if isinstance(f, dict) and f.get('language') == language]
            if found:
                results.setdefault('lines', {})[mode] = {'code': sum(f['code'] for f in found), 'files': len(found)}
    say(results['lines'])


def probe(mode):
    """What each language answers and asks of its database, before any time counts."""
    server = Server(mode)
    try:
        browsers = [log_in(mode) for _ in range(USERS)]
        post = psql("select max(p.id) from posts p join publications q on q.id = p.publication_id where q.slug = 'forge'", database_of(mode))
        paths = {'list': '/admin/forge/posts', 'edit': f'/admin/forge/posts/{post}/edit'}
        first, facts = browsers[0], results['probe'].setdefault(mode, {})
        facts['paths'] = paths
        for name, path in paths.items():
            opened, _ = first.open(path)
            if opened != path:
                raise RuntimeError(f'{path} sends the browser to {opened}')
            for _ in range(20):
                status, headers, content = first.send('GET', path, inertia=True)
                if status != 200:
                    raise RuntimeError(f'{path} answered {status}')
            psql("alter system set pg_stat_statements.track = 'top'; select pg_reload_conf();".replace('; ', ';\n'))
            time.sleep(0.5)
            psql('select pg_stat_statements_reset()')
            for _ in range(20):
                first.send('GET', path, inertia=True)
            which = f"from pg_stat_statements s join pg_database d on d.oid = s.dbid where d.datname = '{database_of(mode)}'"
            calls, ms = psql(f'select sum(calls), sum(total_exec_time) {which}').split('|')
            statements = psql(f"select json_agg(t) from (select calls, round(total_exec_time::numeric, 2) ms, query {which} order by total_exec_time desc) t")
            psql("alter system set pg_stat_statements.track = 'none';\nselect pg_reload_conf();")
            page = json.loads(content)
            (OUT / f'page-{mode}-{name}.json').write_text(json.dumps(page, indent=1, ensure_ascii=False))
            (OUT / f'queries-{mode}-{name}.json').write_text(statements)
            facts[name] = {'component': page['component'], 'bytes': len(content), 'statements': int(calls) / 20, 'database_ms': round(float(ms) / 20, 2),
                           'props': sorted(page['props']), 'headers': {k: v for k, v in headers.items() if k not in ('set-cookie', 'date')}}
            say(mode, name, {k: v for k, v in facts[name].items() if k not in ('props', 'headers')})
        (TMP / f'sessions-{mode}.json').write_text(json.dumps({'cookies': [b.cookie() for b in browsers], 'version': first.version}))
    finally:
        server.stop()


def load(server, stat, mode, page, users, seconds, label):
    out = TMP / 'k6.json'
    out.unlink(missing_ok=True)
    env = {**os.environ, 'SESSIONS': str(TMP / f'sessions-{base(mode)}.json'), 'USERS': str(users), 'DURATION': f'{seconds}s', 'OUT': str(out),
           'PATHNAME': results['probe'][base(mode)]['paths'][page], 'K6_NO_USAGE_REPORT': 'true'}
    cpu, database, started = server.cpu(), database_cpu(stat), time.monotonic()
    k6 = subprocess.Popen(['taskset', '-c', LOAD_CPUS, 'k6', 'run', '--quiet', '--no-usage-report', str(HERE / 'load.js')], env=env, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
    memory = []
    while k6.poll() is None:
        time.sleep(1)
        memory.append(server.memory()['total_mb'])
    wall = time.monotonic() - started
    if not out.exists():
        raise RuntimeError(f'k6: {k6.stdout.read()[-1500:]}')
    metrics = json.loads(out.read_text())
    took, count = metrics['http_req_duration']['values'], metrics['http_reqs']['values']['count']
    return {'mode': mode, 'page': page, 'load': label, 'users': users, 'seconds': seconds, 'requests': count, 'per_second': round(metrics['http_reqs']['values']['rate'], 1),
            'bad': metrics.get('bad', {}).get('values', {}).get('count', 0), **{k: round(took[k], 2) for k in ('avg', 'min', 'med', 'p(90)', 'p(95)', 'p(99)', 'max')},
            'app_cpu_ms': round((server.cpu() - cpu) * 1000 / count, 2), 'database_cpu_ms': round((database_cpu(stat) - database) * 1000 / count, 2),
            'app_cpus_used': round((server.cpu() - cpu) / wall, 2), 'database_cpus_used': round((database_cpu(stat) - database) / wall, 2),
            'memory_mb': {'median': statistics.median(memory), 'peak': max(memory)}}


def turn(round_, mode, stat):
    server = Server(mode)
    try:
        for page in ('list', 'edit'):
            # One answer of each page, and then no work.
            sessions = json.loads((TMP / f'sessions-{base(mode)}.json').read_text())
            status, headers, _ = request('GET', results['probe'][base(mode)]['paths'][page], {'Cookie': sessions['cookies'][0], 'X-Inertia': 'true', 'X-Inertia-Version': sessions['version']})
            if status != 200:
                raise RuntimeError(f'{page} answered {status} {headers}')
        time.sleep(3)
        if base(mode) in ('fpm', 'octane'):
            results.setdefault('opcache', {})[mode] = json.loads(request('GET', '/opcache-check.php')[2])
        entry = {'round': round_, 'mode': mode, 'ready_ms': server.ready_ms, 'first_page_ms': server.first_page_ms, 'memory_rest': server.memory(), 'loads': []}
        for page in ('list', 'edit'):
            load(server, stat, mode, page, WORKERS, 5, 'warm')
        for page in ('list', 'edit'):
            entry['loads'].append(load(server, stat, mode, page, 1, 12, 'one'))
        for page in ('list', 'edit'):
            entry['loads'].append(load(server, stat, mode, page, USERS, 20, 'many'))
        time.sleep(3)
        entry['memory_after'] = server.memory()
        results['turns'].append(entry)
        for one in entry['loads']:
            say(round_, mode, one['page'], one['load'], f"{one['med']} ms p50, {one['p(95)']} ms p95, {one['per_second']}/s, bad {one['bad']}, app {one['app_cpu_ms']} ms CPU, db {one['database_cpu_ms']}, used {one['app_cpus_used']}+{one['database_cpus_used']}, {one['memory_mb']}")
        say(round_, mode, 'rest', entry['memory_rest'], 'after', entry['memory_after'], 'ready', entry['ready_ms'], entry['first_page_ms'])
    finally:
        server.stop()


def starts(mode):
    took = []
    for _ in range(5):
        server = Server(mode)
        took.append([server.ready_ms, server.first_page_ms])
        server.stop()
    results['starts'][mode] = took
    say('starts', mode, took)


def main():
    shutil.rmtree(OUT, ignore_errors=True)
    OUT.mkdir(parents=True)
    TMP.mkdir(parents=True, exist_ok=True)
    machine()
    stat = database()
    check_load()
    guarded('install', install)
    guarded('lines', lines)
    guarded('build go', build_go)
    guarded('seed go', seed_one, 'go', [BINARY['go']])
    guarded('seed php', seed_one, 'fpm', ['php', 'artisan'])
    guarded('build php', build_php)
    for directory in (PHP, OCTANE):
        shutil.copy(HERE / 'opcache-check.php', directory / 'public')
    for mode in ('go', 'fpm', 'octane'):
        guarded(f'probe {mode}', probe, mode)
    if results['errors']:
        sys.exit('stopped before the long build: ' + '; '.join(results['errors']))
    guarded('build rust', build_rust)
    guarded('seed rust', seed_one, 'rust', [BINARY['rust']])
    guarded('probe rust', probe, 'rust')
    guarded('sizes', sizes)
    for round_, order in enumerate((('rust', 'go', 'fpm', 'octane'), ('octane', 'fpm', 'go', 'rust'), ('go', 'octane', 'rust', 'fpm'), ('fpm', 'rust', 'octane', 'go'))):
        if elapsed() > 48 * 60:
            results['errors'].append(f'round {round_ + 1} left out for time')
            break
        for mode in order:
            guarded(f'turn {round_ + 1} {mode}', turn, round_ + 1, mode, stat)
    for mode in VARIANTS:
        if elapsed() < 50 * 60:
            guarded(f'turn 0 {mode}', turn, 0, mode, stat)
    say('opcache', json.dumps(results.get('opcache')))
    for mode in MODES:
        if elapsed() < 54 * 60:
            guarded(f'starts {mode}', starts, mode)
    say('errors', results['errors'])


main()
