<?php

declare(strict_types=1);

namespace Halogen\Testing;

use Closure;
use Halogen\Accounts\MultiFactor\SecondFactorSession;
use Halogen\Accounts\ResetPasswordLink;
use Halogen\Accounts\VerifyEmailLink;
use Halogen\Icons\IconDrawings;
use Illuminate\Contracts\Auth\Authenticatable;
use Illuminate\Contracts\Foundation\Application;
use Illuminate\Contracts\Http\Kernel;
use Illuminate\Contracts\Routing\ResponseFactory;
use Illuminate\Http\Request;
use Illuminate\Http\UploadedFile;
use Illuminate\Notifications\Events\NotificationSending;
use Illuminate\Session\ArraySessionHandler;
use Illuminate\Session\SessionManager;
use Illuminate\Support\Facades\Auth;
use Illuminate\Support\Facades\Cookie;
use Illuminate\Support\Facades\Date;
use Illuminate\Support\Facades\Event;
use Illuminate\Support\Facades\Redirect;
use Illuminate\Support\Facades\Route;
use Illuminate\Support\Facades\Session;
use Inertia\Inertia;
use stdClass;
use Symfony\Component\HttpFoundation\Request as SymfonyRequest;
use Symfony\Component\HttpFoundation\Response;
use Symfony\Component\HttpFoundation\StreamedResponse;

/**
 * One run of a conformance case, with a browser of its own for each persona.
 *
 * @internal
 */
final class HttpCase
{
    private const int REDIRECTS = 10;

    private readonly FakeAuthenticator $authenticator;

    // What the step before answered.
    private string $answered = '';

    /** @var array<string, array<string, string>> */
    private array $cookies = [];

    private ?HalogenPage $page = null;

    private ?string $renderer = null;

    private readonly CaseMatcher $matcher;

    private ?string $resetLink = null;

    private ?string $verificationLink = null;

    /**
     * @param  Closure(string): Authenticatable  $persona
     * @param  (Closure(Request, (Closure(): void)|null): Response)|null  $serve
     */
    public function __construct(
        private readonly string $name,
        private readonly stdClass $case,
        private readonly Application $app,
        private readonly Closure $persona,
        private readonly ?string $guard,
        private readonly ?Closure $serve,
    ) {
        $this->matcher = new CaseMatcher;
        $this->authenticator = new FakeAuthenticator;
    }

    /** The first step whose answer differs, or null when each is as the case expects. */
    public function problem(): ?string
    {
        // The array driver keeps its sessions in the store that a request ends with. A case about the table names its driver.
        if (config('session.driver') !== 'database') {
            $handler = new ArraySessionHandler(120);
            $this->app->make(SessionManager::class)->extend('halogen-case', fn () => $handler);
            config(['session.driver' => 'halogen-case']);
        }

        Event::listen(NotificationSending::class, function (NotificationSending $sending): void {
            if ($sending->notification instanceof ResetPasswordLink) {
                $this->resetLink = $sending->notification->url;
            }
            if ($sending->notification instanceof VerifyEmailLink) {
                $this->verificationLink = $sending->notification->url;
            }
        });

        /** @var list<stdClass> $steps */
        $steps = $this->case->steps;
        foreach ($steps as $at => $step) {
            /** @var stdClass $request */
            $request = $step->request;
            /** @var stdClass $expected */
            $expected = $step->response;
            $problems = $this->check($request, $this->expected($expected), $this->send($request));
            if ($problems !== []) {
                return "The case {$this->name}, step ".($at + 1).":\n  ".implode("\n  ", $problems);
            }
        }

        return null;
    }

    private function expected(stdClass $response): stdClass
    {
        $expected = clone $response;
        $accepted = $response->php ?? null;
        unset($expected->rust, $expected->go, $expected->php);
        if ($accepted instanceof stdClass) {
            /** @var stdClass $expected */
            $expected = json_decode((string) json_encode($expected));
            foreach ((array) $accepted->replace as $pointer => $value) {
                CaseMatcher::replace($expected, (string) $pointer, $value);
            }
        }

        return $expected;
    }

    private function send(stdClass $step): Response
    {
        if (is_int($step->travel ?? null)) {
            Date::setTestNow(Date::now()->addSeconds($step->travel));
        }
        $persona = $this->text($step->persona ?? $this->case->persona ?? '');
        $path = str_replace('{renderer}', $this->renderer ?? '', $this->matcher->filled($this->text($step->path)));
        $query = array_map($this->text(...), (array) ($step->query ?? []));
        $url = $this->absolute($path).($query === [] ? '' : '?'.http_build_query($query));
        $headers = $this->headers($step);
        $form = array_map(fn (mixed $value): string => $this->matcher->filled($this->text($value)), (array) ($step->form ?? []));
        $json = isset($step->json) ? $this->matcher->filledJson($step->json) : null;
        if (isset($step->passkey)) {
            $json = (object) [...(array) $json, 'credential' => $step->passkey === 'create' ? $this->authenticator->create($this->answered) : $this->authenticator->get($this->answered)];
        }
        $body = match (true) {
            $json !== null => (string) json_encode($json),
            $form !== [] && ! isset($step->files) => http_build_query($form),
            default => $this->text($step->body ?? ''),
        };

        $response = $this->dispatch($persona, $this->text($step->method), $url, $headers, $form, $this->files($step), $body, $this->text($step->ip ?? '127.0.0.1'));
        for ($followed = 0; ($step->followRedirects ?? false) === true && $response->isRedirect() && $followed < self::REDIRECTS; $followed++) {
            $location = (string) $response->headers->get('Location');
            unset($headers['Content-Type']);
            $response = $this->dispatch($persona, 'GET', $this->absolute($location), $headers, [], [], '', $this->text($step->ip ?? '127.0.0.1'));
        }

        return $response;
    }

    /** @return array<string, string> */
    private function headers(stdClass $step): array
    {
        $partial = $step->partial ?? null;
        $isInertia = ($step->inertia ?? false) === true || $partial instanceof stdClass;
        $headers = [
            // What a browser says of a request from the panel's own page, which the forgery check reads.
            'Sec-Fetch-Site' => 'same-origin',
            ...(isset($step->json) ? ['Content-Type' => 'application/json', 'Accept' => 'application/json'] : []),
            ...(isset($step->from) ? ['Referer' => $this->absolute($this->matcher->filled($this->text($step->from)))] : []),
        ];
        if ($isInertia) {
            $headers = [
                ...$headers,
                'X-Inertia' => 'true',
                'X-Requested-With' => 'XMLHttpRequest',
                'Accept' => 'text/html, application/xhtml+xml',
                'X-Inertia-Version' => $this->text($step->version ?? $this->page->version ?? ''),
                ...(($step->keepsOnceProps ?? false) === true ? ['X-Inertia-Except-Once-Props' => implode(',', $this->page->onceProps ?? [])] : []),
            ];
        }
        if ($partial instanceof stdClass) {
            $names = fn (mixed $names): string => implode(',', array_map($this->text(...), (array) $names));
            $headers = [
                ...$headers,
                'X-Inertia-Partial-Component' => $this->text($partial->component),
                ...(isset($partial->only) ? ['X-Inertia-Partial-Data' => $names($partial->only)] : []),
                ...(isset($partial->except) ? ['X-Inertia-Partial-Except' => $names($partial->except)] : []),
            ];
        }
        foreach ((array) ($step->headers ?? []) as $name => $value) {
            $headers = array_filter($headers, fn (string $set): bool => strcasecmp($set, (string) $name) !== 0, ARRAY_FILTER_USE_KEY);
            $headers[(string) $name] = $this->matcher->filled($this->text($value));
        }

        return $headers;
    }

    /** @return array<string, UploadedFile> */
    private function files(stdClass $step): array
    {
        $files = [];
        foreach ((array) ($step->files ?? []) as $field => $file) {
            assert($file instanceof stdClass);
            $name = $this->text($file->name);
            $files[(string) $field] = is_int($file->width ?? null) && is_int($file->height ?? null)
                ? UploadedFile::fake()->image($name, $file->width, $file->height)
                : UploadedFile::fake()->createWithContent($name, $this->text($file->content ?? ''));
        }

        return $files;
    }

    /**
     * @param  array<string, string>  $headers
     * @param  array<string>  $form
     * @param  array<string, UploadedFile>  $files
     */
    private function dispatch(string $persona, string $method, string $url, array $headers, array $form, array $files, string $body, string $ip): Response
    {
        $login = $persona === '' ? null : function () use ($persona): void {
            // Read again for each request, since the steps before it may have changed the user.
            $user = ($this->persona)($persona);
            Auth::guard($this->guard)->setUser($user);
            // Whom the case acts as passed their second factor too.
            Session::put(SecondFactorSession::passed($this->guard ?? Auth::getDefaultDriver(), $user));
        };
        $server = ['REMOTE_ADDR' => $ip];
        foreach ($headers as $name => $value) {
            $name = strtoupper(strtr($name, '-', '_'));
            $server[$name === 'CONTENT_TYPE' ? $name : "HTTP_{$name}"] = $value;
        }
        // As a server's front controller does, which reads a JSON body into the input.
        $request = Request::createFromBase(SymfonyRequest::create($url, $method, $form, $this->cookies[$persona] ?? [], $files, $server, $body));

        // Laravel skips the forgery check in the environment `testing`, by that exact name. The panel's badge reads the same.
        $environment = (string) $this->app->environment();
        $this->app->detectEnvironment(fn (): string => 'Testing');
        try {
            $response = $this->serve === null ? $this->serve($request, $login) : ($this->serve)($request, $login);
        } finally {
            $this->app->detectEnvironment(fn (): string => $environment);
        }
        $response = self::read($response);
        foreach ($response->headers->getCookies() as $cookie) {
            if ($cookie->isCleared()) {
                unset($this->cookies[$persona][$cookie->getName()]);
            } else {
                $this->cookies[$persona][$cookie->getName()] = (string) $cookie->getValue();
            }
        }

        return $response;
    }

    // A stream runs as it is sent. Symfony adds a charset to the type of events, which has no other.
    private static function read(Response $response): Response
    {
        $type = (string) $response->headers->get('Content-Type');
        $isOfEvents = str_starts_with($type, 'text/event-stream');
        if (! $response instanceof StreamedResponse || ! $isOfEvents && ! str_starts_with($type, 'text/csv')) {
            return $response;
        }
        $body = '';
        ob_start(function (string $sent) use (&$body): string {
            $body .= $sent;

            return '';
        });
        try {
            $response->sendContent();
        } finally {
            ob_end_clean();
        }
        $read = new Response($body, $response->getStatusCode());
        $read->headers = clone $response->headers;
        $read->headers->set('Content-Type', $isOfEvents ? 'text/event-stream' : $type);

        return $read;
    }

    /** @param (Closure(): void)|null $login */
    private function serve(Request $request, ?Closure $login): Response
    {
        $this->forgetRequest();
        if ($login !== null) {
            $login();
        }
        $kernel = $this->app->make(Kernel::class);
        $response = $kernel->handle($request);
        $kernel->terminate($request, $response);

        return $response;
    }

    // What a worker drops between two requests.
    private function forgetRequest(): void
    {
        $this->app->make(SessionManager::class)->forgetDrivers();
        $this->app->forgetInstance('session.store');
        // It holds the session that a redirect flashes to.
        $this->app->forgetInstance('redirect');
        $this->app->forgetInstance(ResponseFactory::class);
        Redirect::clearResolvedInstance('redirect');
        $this->app->forgetScopedInstances();
        // Each route keeps the controller that it made, with what the request before gave it.
        foreach (Route::getRoutes()->getRoutes() as $route) {
            $route->flushController();
        }
        Auth::forgetGuards();
        $this->app->forgetInstance('auth.driver');
        Cookie::flushQueuedCookies();
        Inertia::flushShared();
    }

    /** @return list<string> */
    private function check(stdClass $step, stdClass $expected, Response $response): array
    {
        $problems = [];
        $body = $this->answered = (string) $response->getContent();
        if ($response->getStatusCode() !== $expected->status) {
            $problems[] = "the status is {$response->getStatusCode()}, not ".$this->text($expected->status).': '.mb_substr($body, 0, 500);
        }
        foreach ((array) ($expected->headers ?? []) as $name => $value) {
            $name = (string) $name;
            // Symfony adds `private`, which `no-store` already implies, and sorts the two.
            $held = str_replace('no-store, private', $value === 'private, no-store' ? $value : 'no-store', array_map(strval(...), $response->headers->all($name)));
            $problems = [...$problems, ...match (true) {
                $value === null => $held === [] ? [] : ["the header {$name} is ".implode(', ', array_map(strval(...), $held)).', not absent'],
                $held === [] => ["the header {$name} is missing"],
                default => $this->matcher->problems($value, implode(', ', $held), "the header {$name}"),
            }];
        }
        if (($expected->redirect ?? null) instanceof stdClass) {
            [$url, $query] = [...explode('?', (string) $response->headers->get('Location'), 2), ''];
            parse_str($query, $parameters);
            $location = (object) ['url' => $url, 'query' => (object) $parameters];
            $problems = [...$problems, ...$this->matcher->problems($expected->redirect, $location, 'redirect')];
        } elseif (isset($expected->redirect)) {
            $location = (string) $response->headers->get('Location');
            $redirect = $this->matcher->filled($this->text($expected->redirect));
            if ($this->relative($location) !== $redirect && $location !== $redirect) {
                $problems[] = "the redirect is to {$location}, not {$redirect}";
            }
        }
        if (isset($expected->stream)) {
            preg_match_all('/^data: ({.*)$/m', $body, $events);
            $chunks = array_map(json_decode(...), $events[1]);
            $problems = [...$problems, ...self::undrawn($chunks, 'stream'), ...$this->matcher->problems($expected->stream, $chunks, 'stream')];
        }
        if (isset($expected->json)) {
            $json = json_decode($body);
            $problems = [...$problems, ...(json_last_error() === JSON_ERROR_NONE
                ? [...self::undrawn($json, 'json'), ...$this->matcher->problems($expected->json, $json, 'json')]
                : ["the body isn't JSON: {$body}"])];
        }
        foreach ((array) ($expected->meta ?? []) as $name => $value) {
            $content = preg_match('/<meta [^>]*\bname="'.preg_quote((string) $name, '/').'"[^>]*\bcontent="([^"]*)"/', $body, $found) === 1 ? $found[1] : null;
            $problems = [...$problems, ...match (true) {
                $value === null => $content === null ? [] : ["the meta tag {$name} is \"{$content}\", not absent"],
                $content === null => ["the meta tag {$name} is missing"],
                default => $this->matcher->problems($value, $content, "the meta tag {$name}"),
            }];
        }
        if (isset($expected->body) && $body !== $expected->body) {
            $problems[] = 'the body is '.$this->text(json_encode($body)).', not '.$this->text(json_encode($expected->body));
        }
        if (isset($expected->resetLink)) {
            $problems = [...$problems, ...($this->resetLink === null
                ? ['no password reset email was queued']
                : $this->matcher->problems($expected->resetLink, $this->resetLink, 'resetLink'))];
        }
        if (isset($expected->verificationLink)) {
            $problems = [...$problems, ...($this->verificationLink === null
                ? ['no verification email was queued']
                : $this->matcher->problems($expected->verificationLink, $this->verificationLink, 'verificationLink'))];
        }
        if (preg_match('#/vendor/halogen-([^/"]+)/app\.js#', $body, $found) === 1) {
            $this->renderer = $found[1];
        }
        if ($response->isRedirection() || ! $response->headers->has('X-Inertia') && ! isset($expected->component)) {
            return $problems;
        }
        $page = HalogenPage::read($body);
        if ($page === null) {
            return [...$problems, 'the response is no page'];
        }

        return [...$problems, ...$this->checkPage($page, $expected, isset($step->partial))];
    }

    /** @return list<string> */
    private function checkPage(HalogenPage $page, stdClass $expected, bool $isPartial): array
    {
        $problems = [...ContractValidator::page($page, $isPartial), ...self::undrawn([$page->props, $page->flash], 'page')];
        foreach (ContractValidator::hostProps($page) as $name) {
            $problems[] = "the page shares the prop {$name}, which the contract doesn't name";
        }
        if (isset($expected->component) && $page->component !== $expected->component) {
            $problems[] = "the component is {$page->component}, not ".$this->text($expected->component);
        }
        $props = clone $page->props;
        $errors = $props->errors ?? new stdClass;
        unset($props->errors);
        foreach (['props' => $props, 'flash' => $page->flash, 'errors' => $errors] as $part => $held) {
            if (isset($expected->{$part})) {
                $problems = [...$problems, ...$this->matcher->problems($expected->{$part}, $held, $part)];
            }
        }
        $this->page = $page;

        return $problems;
    }

    /**
     * A renderer draws an icon from the drawing that comes with its name, and from nowhere else.
     *
     * @return list<string>
     */
    private static function undrawn(mixed $answer, string $what): array
    {
        $undrawn = IconDrawings::undrawn($answer);

        return $undrawn === [] ? [] : ["the {$what} names icons without their drawings: ".implode(', ', $undrawn)];
    }

    private function absolute(string $path): string
    {
        return str_contains($path, '://') ? $path : rtrim(config()->string('app.url'), '/').$path;
    }

    private function relative(string $url): string
    {
        $root = $this->absolute('');

        return str_starts_with($url, $root) ? (substr($url, strlen($root)) ?: '/') : $url;
    }

    private function text(mixed $value): string
    {
        return is_string($value) ? $value : (string) json_encode($value);
    }
}
