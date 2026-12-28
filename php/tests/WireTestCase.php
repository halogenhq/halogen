<?php

declare(strict_types=1);

namespace Halogen\Tests;

use Halogen\Ai\AccessTokens;
use Halogen\Ai\Grant;
use Halogen\HalogenServiceProvider;
use Halogen\Schema\AiScope;
use Halogen\Tests\Fixtures\Models\Comment;
use Halogen\Tests\Fixtures\Models\User;
use Halogen\Tests\Fixtures\Newsroom\Editor;
use Halogen\Tests\Fixtures\Newsroom\Publication;
use Halogen\Tests\Fixtures\Providers\AppServiceProvider;
use Halogen\Tests\Fixtures\Wire\CommentPolicy;
use Halogen\Tests\Fixtures\Wire\FeedPanelProvider;
use Halogen\Tests\Fixtures\Wire\WirePanelProvider;
use Illuminate\Support\Facades\Gate;
use Illuminate\Support\Facades\Storage;
use Illuminate\Testing\TestResponse;
use Inertia\ServiceProvider;
use Laravel\Mcp\Server\McpServiceProvider;
use Symfony\Component\HttpFoundation\Response;

use function Pest\Laravel\call;

/** A panel with tenants and one without pages, both of which programs work in. */
abstract class WireTestCase extends PanelTestCase
{
    protected function setUp(): void
    {
        parent::setUp();
        Gate::policy(Comment::class, CommentPolicy::class);
        Storage::fake('local');
        Storage::fake('public');
    }

    protected function defineEnvironment($app): void
    {
        parent::defineEnvironment($app);
        config(['auth.providers.users.model' => Editor::class, 'queue.batching.database' => config('database.default'), 'cache.stores.file.driver' => 'array']);
    }

    protected function getPackageProviders($app): array
    {
        return [ServiceProvider::class, HalogenServiceProvider::class, McpServiceProvider::class, AppServiceProvider::class, WirePanelProvider::class, FeedPanelProvider::class];
    }

    protected function migrations(): array
    {
        return [...parent::migrations(), dirname(__DIR__).'/database/ai'];
    }

    public static function editor(string $role = 'editor', Publication ...$publications): Editor
    {
        $editor = Editor::query()->create(['name' => 'Ada Lovelace', 'email' => uniqid().'@example.com', 'password' => 'secret-password', 'role' => $role]);
        $editor->publications()->attach(array_map(fn (Publication $publication): int => $publication->id, $publications));

        return $editor;
    }

    /** A token of every scope, unless the test narrows it. */
    public static function token(User $user, string $panel = 'wire', ?Grant $grant = null): string
    {
        return app(AccessTokens::class)->create($panel, $user, 'A script', $grant ?? Grant::make(...AiScope::cases()))->plainText;
    }

    /**
     * @param  array<string, mixed>  $body
     * @param  array<string, string>  $headers
     * @return TestResponse<Response>
     */
    public static function wire(string $token, string $method, string $path, array $body = [], array $headers = []): TestResponse
    {
        $server = ['HTTP_AUTHORIZATION' => "Bearer {$token}", 'HTTP_ACCEPT' => 'application/json', 'CONTENT_TYPE' => 'application/json'];
        foreach ($headers as $name => $value) {
            $server['HTTP_'.strtoupper(strtr($name, '-', '_'))] = $value;
        }

        return call($method, $path, server: $server, content: json_encode((object) $body, JSON_THROW_ON_ERROR));
    }
}
