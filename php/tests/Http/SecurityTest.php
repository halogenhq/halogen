<?php

declare(strict_types=1);

use Halogen\Accounts\EmailAuthentication;
use Halogen\Accounts\MultiFactorAuthentication;
use Halogen\Declarations;
use Halogen\Doctor\Checkup;
use Halogen\Doctor\Finding;
use Halogen\Events\AccessTokenCreated;
use Halogen\Events\AccessTokenRevoked;
use Halogen\Events\AiGrantRefused;
use Halogen\Events\AiToolCalled;
use Halogen\Events\AiToolOutcome;
use Halogen\Events\ImportEnd;
use Halogen\Events\ImportEnded;
use Halogen\Events\SecondFactorChanged;
use Halogen\Events\SecondFactorFailed;
use Halogen\Http\Middleware\RefuseCutForm;
use Halogen\InvalidDeclarations;
use Halogen\Panel;
use Halogen\PanelProvider;
use Halogen\Security\Directive;
use Halogen\Tests\ArchiveTestCase;
use Halogen\Tests\Fixtures\Admin\PlainRenderer;
use Halogen\Tests\Fixtures\Archive\BinderResource;
use Halogen\Tests\Fixtures\Archive\Paper;
use Halogen\Tests\Fixtures\Archive\PaperResource;
use Halogen\Tests\Fixtures\Vault\ProfilePage;
use Illuminate\Contracts\Foundation\Application;
use Illuminate\Filesystem\FilesystemAdapter;
use Illuminate\Http\Request;
use Illuminate\Support\Arr;
use Illuminate\Support\Facades\Auth;
use Illuminate\Support\Facades\Cache;
use Illuminate\Support\Facades\Date;
use Illuminate\Support\Facades\Log;
use Illuminate\Support\Facades\Storage;
use Illuminate\Support\Facades\Vite;
use Illuminate\Support\Sleep;
use Illuminate\Support\Str;
use Illuminate\Testing\TestResponse;
use League\Flysystem\Filesystem;
use League\Flysystem\Local\LocalFilesystemAdapter;
use Symfony\Component\HttpFoundation\Response;
use Symfony\Component\HttpKernel\Exception\HttpException;

use function Pest\Laravel\actingAs;
use function Pest\Laravel\call;
use function Pest\Laravel\get;
use function Pest\Laravel\getJson;
use function Pest\Laravel\post;
use function Pest\Laravel\withCookie;

uses(ArchiveTestCase::class);

/** Serves a panel of papers at `/vault`. */
function vault(Closure $configure): void
{
    $panel = Panel::make('vault')->renderer(PlainRenderer::class)->accessFor('open-admin')->filesDisk('local')->resources([PaperResource::class, BinderResource::class]);
    $configure($panel);
    app()->register(new class(app(), $panel) extends PanelProvider
    {
        public function __construct($app, private readonly Panel $panel)
        {
            parent::__construct($app);
        }

        public function panel(): Panel
        {
            return $this->panel;
        }
    });
}

/** @return TestResponse<Response> */
function sendReport(string $body, string $ip = '192.0.2.1'): TestResponse
{
    return call('POST', '/vault/csp-reports', server: ['REMOTE_ADDR' => $ip, 'CONTENT_TYPE' => 'application/csp-report'], content: $body);
}

/** @param array<string, mixed> $violation */
function violated(array $violation = []): string
{
    return (string) json_encode(['csp-report' => ['document-uri' => 'https://example.com/vault/papers?search=Ada', 'effective-directive' => 'img-src', 'blocked-uri' => 'https://cdn.example.com/a.png?token=1', 'disposition' => 'enforce', 'script-sample' => 'secret()', ...$violation]]);
}

describe('the policy of the pages', function () {
    it("adds the host's sources after the panel's, and names what it left to the default once one is added", function () {
        vault(fn (Panel $panel) => $panel
            ->contentSecurityPolicy(Directive::ImgSrc, ['https://a.example.com'])
            ->contentSecurityPolicy(Directive::ImgSrc, ['https://b.example.com'])
            ->contentSecurityPolicy(Directive::StyleSrc, ['https://maps.example.com'])
            ->contentSecurityPolicy(Directive::FrameSrc, ['https://player.example.com']));

        // The tab's icon of a panel that sets none is a `data:` image.
        $page = get('/vault/login')->assertSee('<link rel="icon" href="data:image/svg+xml;base64,', false);
        $policy = explode('; ', (string) $page->headers->get('Content-Security-Policy'));

        expect($policy)->toContain("img-src 'self' data: blob: https://a.example.com https://b.example.com")
            ->toContain("frame-src 'self' https://player.example.com")
            ->and(array_filter($policy, fn (string $one): bool => str_starts_with($one, 'style-src') && str_ends_with($one, ' https://maps.example.com')))->toHaveCount(2)
            ->and(array_filter($policy, fn (string $one): bool => str_starts_with($one, 'media-src') || str_starts_with($one, 'report')))->toBe([]);
    });

    it('allows the public and the signed address of a disk to images and media', function () {
        config(['filesystems.disks' => [
            ...config()->array('filesystems.disks'),
            'media' => ['driver' => 's3', 'bucket' => 'media', 'url' => 'https://media.example.com/files', 'secret' => 'kept to itself'],
            'drafts' => ['driver' => 's3', 'bucket' => 'drafts'],
            'moving' => ['driver' => 'read-through', 'primary' => ['driver' => 'scoped', 'disk' => 'drafts', 'prefix' => 'forge'], 'fallback' => 'local'],
        ]]);
        $built = [];
        Storage::extend('s3', function (Application $app, array $config) use (&$built): FilesystemAdapter {
            /** @var array{bucket: string, secret: string, url?: string} $config */
            $built[] = $config['secret'];
            $files = new LocalFilesystemAdapter(storage_path('app'));
            $disk = new FilesystemAdapter(new Filesystem($files, Arr::only($config, 'url')), $files, $config);
            $disk->buildTemporaryUrlsUsing(fn (string $path): string => "https://{$config['bucket']}.s3.example.com/{$path}?signature=1");

            return $disk;
        });
        vault(fn (Panel $panel) => $panel->contentSecurityPolicy(Directive::ImgSrc, ['https://a.example.com'])->contentSecurityPolicyDisk('media')->contentSecurityPolicyDisk('moving')->contentSecurityPolicyDisk('local'));

        foreach (range(1, 2) as $time) {
            expect(explode('; ', (string) get('/vault/login')->headers->get('Content-Security-Policy')))
                ->toContain("img-src 'self' data: blob: https://a.example.com https://media.example.com https://media.s3.example.com https://drafts.s3.example.com")
                ->toContain("media-src 'self' https://media.example.com https://media.s3.example.com https://drafts.s3.example.com");
        }
        // Each bucket once, and never with its own keys.
        expect($built)->toBe(['halogen', 'halogen']);
    });

    it('refuses a disk that the application lacks', function () {
        $panel = Panel::make('vault')->renderer(PlainRenderer::class)->accessFor('open-admin')->filesDisk('local')->contentSecurityPolicyDisk('archive');

        expect(fn () => app(Declarations::class)->check([], $panel->definition()))->toThrow(InvalidDeclarations::class, "The panel's contentSecurityPolicyDisk() [archive] names a disk that config/filesystems.php lacks.");
    });

    it('refuses a source that would end the directive, or that runs what has no nonce', function (Directive $directive, string $source, string $problem) {
        expect(fn () => Panel::make('vault')->contentSecurityPolicy($directive, [$source]))->toThrow(InvalidArgumentException::class, $problem);
    })->with([
        [Directive::ImgSrc, '', 'is no source'],
        [Directive::ImgSrc, 'https://a.example.com https://b.example.com', 'is no source'],
        [Directive::ImgSrc, 'https://a.example.com; script-src *', 'is no source'],
        [Directive::ImgSrc, "https://a.example.com\n", 'is no source'],
        [Directive::ImgSrc, 'https://a.example.com,default-src', 'is no source'],
        [Directive::ScriptSrc, '*', 'nonce'],
        [Directive::ScriptSrc, "'Unsafe-Inline'", 'nonce'],
        [Directive::ScriptSrc, "'unsafe-eval'", 'nonce'],
        [Directive::ScriptSrc, "'unsafe-hashes'", 'nonce'],
        [Directive::StyleSrc, "'unsafe-inline'", 'nonce'],
    ]);

    it('reports to the panel or to a service, and refuses nothing where it only reports', function () {
        vault(fn (Panel $panel) => $panel->contentSecurityPolicyReportToPanel()->contentSecurityPolicyReportOnly());
        $page = get('/vault/login')->assertHeaderMissing('Content-Security-Policy')
            ->assertHeader('Reporting-Endpoints', 'halogen-csp="http://localhost/vault/csp-reports"');
        expect($page->headers->get('Content-Security-Policy-Report-Only'))->toEndWith('report-uri http://localhost/vault/csp-reports; report-to halogen-csp');

        expect(fn () => Panel::make('vault')->contentSecurityPolicyReportTo('https://a.example.com; script-src *'))->toThrow(InvalidArgumentException::class);
    });

    it("leaves out Laravel's page of an error, whose style and script have no nonce, only where that page shows", function () {
        app()->instance('fail', new class
        {
            public function handle(): never
            {
                throw new RuntimeException('The request ends here.');
            }
        });
        vault(fn (Panel $panel) => $panel->middleware(['fail']));
        $sent = fn (string $path): ?string => get($path)->headers->get('Content-Security-Policy');

        expect($sent('/vault/login'))->toStartWith("default-src 'self'; script-src 'nonce-");
        config(['app.debug' => true]);
        get('/vault/login')->assertServerError()->assertHeaderMissing('Content-Security-Policy')->assertSee('The request ends here.');
        expect($sent('/archive/login'))->toStartWith("default-src 'self'; script-src 'nonce-");
    });

    it("only reports in the local environment under debug, where Inertia shows Laravel's page of an error in a frame of the page", function (string $environment, bool $debugs, string $header) {
        app()->instance('env', $environment);
        config(['app.debug' => $debugs]);

        $headers = get('/archive/login')->assertOk()->headers;

        expect(array_values(array_filter(['Content-Security-Policy', 'Content-Security-Policy-Report-Only'], $headers->has(...))))->toBe([$header]);
    })->with([
        ['local', true, 'Content-Security-Policy-Report-Only'],
        ['local', false, 'Content-Security-Policy'],
        ['production', true, 'Content-Security-Policy'],
        ['production', false, 'Content-Security-Policy'],
    ]);

    it('loads the client of a running Vite dev server under debug, which reloads the page', function (bool $debugs, string $url, string $socket) {
        $hot = tempnam(sys_get_temp_dir(), 'hot');
        file_put_contents($hot, $url);
        Vite::useHotFile($hot);
        config(['app.debug' => $debugs]);

        $page = get('/archive/login')->assertOk();

        expect(str_contains((string) $page->getContent(), "src=\"{$url}/@vite/client\""))->toBe($debugs)
            ->and($page->headers->get('Content-Security-Policy'))->toContain($socket);
        unlink($hot);
    })->with([
        [true, 'http://[::1]:5173', "connect-src 'self' ws:;"],
        [true, 'https://forge.test:5173', "connect-src 'self' wss:;"],
        [false, 'http://[::1]:5173', "connect-src 'self';"],
    ]);

    it('takes no report where a service does', function () {
        vault(fn (Panel $panel) => $panel->contentSecurityPolicyReportToPanel()->contentSecurityPolicyReportTo('https://reports.example.com/csp'));
        expect(get('/vault/login')->headers->get('Content-Security-Policy'))->toContain('report-uri https://reports.example.com/csp;');
        sendReport(violated())->assertMethodNotAllowed();
    });
});

describe('a report of what a browser refused', function () {
    beforeEach(fn () => vault(fn (Panel $panel) => $panel->contentSecurityPolicyReportToPanel()));

    it('goes to the log without a query, a sample or a line of its own, and starts no session', function () {
        $log = Log::spy();

        sendReport(violated(['source-file' => "https://example.com/app.js?v=1\nadmin logged in", 'line-number' => 7]))->assertNoContent()->assertHeaderMissing('Set-Cookie');

        $log->shouldHaveReceived('warning')->once()->with("The panel's Content Security Policy was violated.", [
            'page' => 'https://example.com/vault/papers', 'directive' => 'img-src', 'blocked' => 'https://cdn.example.com/a.png', 'source' => 'https://example.com/app.js:7', 'disposition' => 'enforce',
        ]);
    });

    it('is at most twenty lines of a request, and of refusals alone', function () {
        $log = Log::spy();
        $one = ['type' => 'csp-violation', 'body' => ['documentURL' => 'https://example.com/vault', 'effectiveDirective' => 'img-src']];

        sendReport((string) json_encode([['type' => 'deprecation', 'body' => []], 'no report', ...array_fill(0, 25, $one)]))->assertNoContent();

        $log->shouldHaveReceived('warning')->times(20);
    });

    it('is refused in no known shape, or over 64 KB', function (string $body, int $status) {
        sendReport($body)->assertStatus($status);
    })->with([['', 400], ['{}', 400], ['"text"', 400], ['{"type":"crash"}', 400], [str_repeat(' ', 64 * 1024).'[]', 413], ['[]', 204]]);

    it('is one of sixty a minute from its network', function () {
        foreach (range(1, 60) as $time) {
            sendReport('[]', "2001:db8:0:1::{$time}")->assertNoContent();
        }
        sendReport('[]', '2001:db8:0:1::ff')->assertTooManyRequests();
        sendReport('[]', '2001:db8:0:2::1')->assertNoContent();
    });
});

describe('the session', function () {
    beforeEach(fn () => vault(fn (Panel $panel) => $panel->sessionLockWait(0)));

    it('is held by one write or visit at a time', function () {
        actingAs(user('editor'));
        withCookie(config()->string('session.cookie'), $id = Str::random(40));
        get('/vault/papers')->assertOk();
        $other = Cache::lock("session:{$id}", 10);
        expect($other->get())->toBeTrue();

        get('/vault/papers')->assertStatus(423)->assertHeader('Retry-After', '1');
        post('/vault/papers', ['title' => 'Lost'])->assertStatus(423);
        expect(Paper::query()->count())->toBe(0);
        // A poll reads the session and writes nothing back.
        get('/vault/papers', ['X-Inertia' => 'true', 'X-Inertia-Version' => version('vault'), 'X-Inertia-Partial-Component' => 'Halogen/Resources/Index', 'X-Inertia-Partial-Data' => 'records'])->assertOk();

        $other->release();
        get('/vault/papers')->assertOk();
    });

    it('is let go once the request ends, and is held by nobody where the panel says so', function () {
        actingAs(user('editor'));
        foreach (range(1, 2) as $time) {
            get('/vault/papers')->assertOk();
        }
        expect(Panel::make('vault')->renderer(PlainRenderer::class)->accessFor('open-admin')->withoutSessionLock()->definition()->security->sessionLock)->toBeNull()
            ->and(fn () => Panel::make('vault')->sessionLock(0))->toThrow(InvalidArgumentException::class);
    });
});

describe('a form of more fields than PHP reads', function () {
    it('is refused, and one that fits is not', function (int $fields, int $status) {
        post('/archive/login', array_fill_keys(array_map(fn (int $one): string => "f{$one}", range(1, $fields)), ''))->assertStatus($status);
    })->with([[1000, 302], [1001, 413]]);

    it('is refused after PHP cut it', function (string $type, string $body, int $kept, bool $isCut) {
        $request = Request::create('/archive/papers', 'POST', ['ids' => $kept === 0 ? [] : range(1, $kept)], server: ['CONTENT_TYPE' => $type], content: $body);
        $answer = fn () => (new RefuseCutForm)->handle($request, fn () => new Response);

        $isCut ? expect($answer)->toThrow(HttpException::class) : expect($answer()->getStatusCode())->toBe(200);
    })->with([
        'a form' => ['application/x-www-form-urlencoded', implode('&', array_fill(0, 1001, 'ids[]=1')), 1000, true],
        'a whole form' => ['application/x-www-form-urlencoded', implode('&', array_fill(0, 1000, 'ids[]=1')), 1000, false],
        'a multipart form' => ['multipart/form-data; boundary=x', '', 1000, true],
        'a whole multipart form' => ['multipart/form-data; boundary=x', '', 999, false],
        'JSON, which nothing cuts' => ['application/json', '[]', 1000, false],
    ]);
});

describe('the uploads that wait', function () {
    it('are refused once they hold more than the panel lets a user keep', function () {
        $size = strlen(png());
        vault(fn (Panel $panel) => $panel->maxPendingUploadBytes($size * 2));
        actingAs(user('editor'));
        upload(sent(png()), panel: 'vault')->assertOk();
        upload(sent(png()), panel: 'vault')->assertOk();
        upload(sent(png()), panel: 'vault')->assertUnprocessable()->assertJsonValidationErrors(['file' => 'unsaved uploads']);

        switchTo(user('editor', 'grace@example.com'));
        upload(sent(png()), panel: 'vault')->assertOk();

        Date::setTestNow(now()->addDay()->addMinute());
        upload(sent(png()), panel: 'vault')->assertOk();
    });

    it('wait their turn, and one that waited too long may be sent again', function () {
        vault(fn (Panel $panel) => $panel->maxPendingUploadBytes(1_000_000));
        actingAs(user('editor'));
        Sleep::fake(syncWithCarbon: true);
        $turn = 'halogen.uploads:halogen-tmp/'.hash('xxh128', serialize(['web', (string) Auth::id()]));
        $other = Cache::lock($turn, 60);
        expect($other->get())->toBeTrue();

        upload(sent(png()), panel: 'vault')->assertStatus(423)->assertHeader('Retry-After', '1')->assertJson(['message' => 'Your last request is still running. Try again in a moment.']);
        expect(Storage::disk('local')->allFiles('halogen-tmp'))->toBe([]);

        $other->release();
        upload(sent(png()), panel: 'vault')->assertOk();
    });

    it('may be on a public disk where the panel says so', function () {
        config(['filesystems.disks.public.visibility' => 'public']);
        $desk = Panel::make('desk')->renderer(PlainRenderer::class)->accessFor('open-desk')->filesDisk('public');
        $check = fn (Panel $panel) => app(Declarations::class)->check([new PaperResource, new BinderResource], $panel->definition());
        expect(fn () => $check($desk))->toThrow(InvalidDeclarations::class, 'a public disk');
        $check($desk->allowPublicFilesDisk());

        vault(fn (Panel $panel) => $panel->filesDisk('public')->allowPublicFilesDisk());
        actingAs(user('editor'));
        upload(sent(png()), panel: 'vault')->assertOk();
    });
});

it('encrypts the history of the browser, unless the panel says otherwise', function () {
    vault(fn (Panel $panel) => $panel->withoutHistoryEncryption());
    $encrypts = fn (string $panel): mixed => getJson("/{$panel}/login", ['X-Inertia' => 'true', 'X-Inertia-Version' => version($panel)])->json('encryptHistory');

    expect($encrypts('archive'))->toBeTrue()->and($encrypts('vault'))->not->toBeTrue();
});

it('tells the doctor of a history that is readable after a logout', function () {
    vault(fn (Panel $panel) => $panel->withoutHistoryEncryption());
    $findings = array_column(app(Checkup::class)->reports()['panels'], 'findings', 'id');
    $told = fn (string $panel): bool => array_any($findings[$panel], fn (Finding $finding): bool => str_contains($finding->text, 'withoutHistoryEncryption()'));

    expect($told('vault'))->toBeTrue()->and($told('archive'))->toBeFalse();
});

it('names what a server of its own lacks', function (Closure $configure, array $fix, string $text) {
    /** @var array<string, mixed> $fix */
    config(['broadcasting.default' => 'log', 'mail.default' => 'log', 'filesystems.links' => [public_path('no-such-link') => config('filesystems.disks.public.root')]]);
    vault($configure);
    $told = fn (string $panel): bool => array_any(array_column(app(Checkup::class)->reports()['panels'], 'findings', 'id')[$panel], fn (Finding $finding): bool => $finding->text === $text);
    expect($told('vault'))->toBeFalse();
    app()->detectEnvironment(fn (): string => 'production');

    expect($told('vault'))->toBeTrue();
    config($fix);
    expect($told('vault'))->toBeFalse();
})->with([
    'a Reverb server' => [
        fn (Panel $panel) => $panel->broadcasting(),
        ['broadcasting.default' => 'reverb', 'broadcasting.connections.reverb' => ['driver' => 'reverb', 'key' => 'shop-key', 'options' => ['host' => 'localhost', 'port' => 8080]]],
        '`broadcasting()` is on, and the default broadcast connection [log] names no Reverb server, so lists poll and no page gets a broadcast notification: set `BROADCAST_CONNECTION=reverb` and the `REVERB_*` settings.',
    ],
    'a mailer for the codes' => [
        fn (Panel $panel) => $panel->profile(ProfilePage::class)->multiFactorAuthentication(MultiFactorAuthentication::make()->email(EmailAuthentication::make())),
        ['mail.default' => 'smtp'],
        "The default mailer [log] sends nothing, so nobody gets the panel's emails: set `MAIL_MAILER` to one that delivers.",
    ],
    'a mailer for the change of an address' => [
        fn (Panel $panel) => $panel->emailChangeVerification(),
        ['mail.default' => 'smtp'],
        "The default mailer [log] sends nothing, so nobody gets the panel's emails: set `MAIL_MAILER` to one that delivers.",
    ],
    'the link of its public files' => [
        fn (Panel $panel) => $panel,
        ['filesystems.links' => []],
        'The files of the [public] disk have addresses under ['.'public/no-such-link], which isn\'t there, so their images are broken: run `php artisan storage:link`.',
    ],
]);

it('logs who came and who was refused, and never a password', function () {
    $ada = user('editor');
    $log = Log::spy();

    post('/archive/login', ['email' => 'ada@example.com', 'password' => 'wrong-password']);
    post('/archive/login', ['email' => 'ada@example.com', 'password' => 'secret-password'])->assertRedirect();
    post('/archive/logout');

    $log->shouldHaveReceived('warning')->once()->with('Panel login failed', ['panel' => 'archive', 'login' => 'ada@example.com', 'ip' => '127.0.0.1']);
    $log->shouldHaveReceived('info')->with('Panel login', ['panel' => 'archive', 'actor' => $ada->getKey(), 'ip' => '127.0.0.1']);
    $log->shouldHaveReceived('info')->with('Panel logout', ['panel' => 'archive', 'actor' => $ada->getKey()]);
});

it('logs what gave a program access and what took it away, by the ID of its token', function () {
    $log = Log::spy();
    $created = new AccessTokenCreated('archive', '1', '7', 'Warehouse', ['read'], null, now(), '127.0.0.1');

    event($created);
    event(new AccessTokenRevoked('archive', '2', '1', '7', 'Warehouse', '127.0.0.1'));
    event(new AiGrantRefused('archive', 'https://login.example.com', 'app', 'expired', '192.0.2.1'));
    event(new AiToolCalled('archive', '1', null, 3, 'list-records', 'papers', 25, AiToolOutcome::Answered));

    $log->shouldHaveReceived('info')->with('Panel access token created', get_object_vars($created));
    $log->shouldHaveReceived('info')->with('Panel access token revoked', ['panel' => 'archive', 'actor' => '2', 'user' => '1', 'token' => '7', 'name' => 'Warehouse', 'ip' => '127.0.0.1']);
    $log->shouldHaveReceived('info')->with('Panel AI tool called', ['panel' => 'archive', 'actor' => '1', 'origin' => null, 'tenant' => 3, 'tool' => 'list-records', 'resource' => 'papers', 'records' => 25, 'outcome' => 'answered']);
    $log->shouldHaveReceived('warning')->with('Panel AI grant refused', ['panel' => 'archive', 'issuer' => 'https://login.example.com', 'client' => 'app', 'reason' => 'expired', 'ip' => '192.0.2.1']);
});

it('logs a second factor that failed or was turned off, and an import that stopped, as a warning', function () {
    $log = Log::spy();

    event(new SecondFactorFailed('archive', 1, 'app', '192.0.2.1'));
    event(new SecondFactorChanged('archive', 1, 'app', false, '192.0.2.1'));
    event(new SecondFactorChanged('archive', 1, 'email', true, '192.0.2.1'));
    event(new ImportEnded('archive', PaperResource::class, 1, 40, 2, ImportEnd::Failed));

    $log->shouldHaveReceived('warning')->with('Panel second factor failed', ['panel' => 'archive', 'actor' => 1, 'factor' => 'app', 'ip' => '192.0.2.1']);
    $log->shouldHaveReceived('log')->with('warning', 'Panel second factor disabled', ['panel' => 'archive', 'actor' => 1, 'factor' => 'app', 'isEnabled' => false, 'ip' => '192.0.2.1']);
    $log->shouldHaveReceived('log')->with('info', 'Panel second factor enabled', ['panel' => 'archive', 'actor' => 1, 'factor' => 'email', 'isEnabled' => true, 'ip' => '192.0.2.1']);
    $log->shouldHaveReceived('log')->with('warning', 'Panel import failed', ['panel' => 'archive', 'resource' => PaperResource::class, 'actor' => 1, 'written' => 40, 'failed' => 2, 'tenant' => null]);
});
