<?php

declare(strict_types=1);

namespace Tests;

use Illuminate\Contracts\Auth\Authenticatable;
use Illuminate\Database\DatabaseManager;
use Illuminate\Foundation\Application;
use Illuminate\Http\Request;
use Illuminate\Session\SessionManager;
use Illuminate\Support\Arr;
use Illuminate\Support\Facades\Auth;
use Illuminate\Support\Facades\Event;
use Laravel\Octane\ApplicationFactory;
use Laravel\Octane\Events\RequestReceived;
use Laravel\Octane\RequestContext;
use Laravel\Octane\Testing\Fakes\FakeClient;
use Laravel\Octane\Worker;
use RuntimeException;
use Symfony\Component\HttpFoundation\Response;

/** One worker of Octane's on the test's application, which serves each request from it. */
final class OctaneWorker
{
    private readonly FakeClient $client;

    private ?Worker $worker = null;

    private ?Authenticatable $user = null;

    public function __construct(private readonly Application $app)
    {
        $this->client = new FakeClient([]);
    }

    public function serve(Request $request, ?Authenticatable $user = null): Response
    {
        $this->worker ??= $this->boot();
        $this->user = $user;
        $this->worker->handle($request, new RequestContext(['request' => $request]));
        // The test reads the database between two requests, which a worker never does.
        $this->app->make(DatabaseManager::class)->setApplication($this->app);
        if ($this->client->errors !== []) {
            throw new RuntimeException((string) json_encode($this->client->errors));
        }
        $response = Arr::last((array) $this->client->responses);

        return $response instanceof Response ? $response : throw new RuntimeException('The worker answered nothing.');
    }

    private function boot(): Worker
    {
        // The application booted with another driver than the case's.
        $this->app->make(SessionManager::class)->forgetDrivers();
        $this->app->forgetInstance('session.store');
        $worker = new Worker(new class($this->app) extends ApplicationFactory
        {
            public function __construct(private readonly Application $app)
            {
                parent::__construct($app->basePath());
            }

            /** @param array<string, mixed> $initialInstances */
            public function createApplication(array $initialInstances = []): Application
            {
                foreach ($initialInstances as $abstract => $instance) {
                    $this->app->instance($abstract, $instance);
                }

                return $this->warm($this->app);
            }
        }, $this->client);
        $worker->boot();
        // After Octane's own, which forget who was logged in.
        Event::listen(function (RequestReceived $event): void {
            if ($this->user !== null) {
                Auth::setUser($this->user);
            }
        });

        return $worker;
    }
}
