<?php

declare(strict_types=1);

use Halogen\DevMcp\DevelopedPanels;
use Halogen\DevMcp\DevServer;
use Halogen\DevMcp\FreshProcess;
use Halogen\DevMcp\Refusal;
use Halogen\Eloquent\Columns;
use Halogen\Form\Field;
use Halogen\Form\TextInput;
use Halogen\HalogenServiceProvider;
use Halogen\Http\ResourceAccess;
use Halogen\PanelDefinition;
use Halogen\Tenancy\CurrentTenant;
use Halogen\Tests\Fixtures\Newsroom\Editor;
use Halogen\Tests\Fixtures\Newsroom\Issue;
use Halogen\Tests\Fixtures\Newsroom\IssueResource;
use Halogen\Tests\Fixtures\Newsroom\Publication;
use Halogen\Tests\MigratedTables;
use Halogen\Tests\NewsroomTestCase;
use Illuminate\Process\PendingProcess;
use Illuminate\Support\Facades\Artisan;
use Illuminate\Support\Facades\Auth;
use Illuminate\Support\Facades\Process;
use Illuminate\Support\Facades\Schema;
use Laravel\Mcp\Facades\Mcp;
use Laravel\Mcp\Server\McpServiceProvider;
use Laravel\Mcp\Server\Registrar;
use Laravel\Mcp\Server\Transport\FakeTransporter;

uses(NewsroomTestCase::class);

beforeEach(function () {
    app()->register(McpServiceProvider::class);
});

/**
 * What the server's answer holds at the path.
 *
 * @param  array<string, mixed>  $params
 */
function devServerAnswer(string $path, string $method, array $params = []): mixed
{
    $transport = new class extends FakeTransporter
    {
        public string $sent = '';

        public function send(string $message): void
        {
            $this->sent = $message;
        }
    };
    $server = app()->make(DevServer::class, ['transport' => $transport]);
    $server->start();
    $server->handle((string) json_encode(['jsonrpc' => '2.0', 'id' => 1, 'method' => $method, 'params' => (object) $params]));

    return data_get(json_decode($transport->sent, flags: JSON_THROW_ON_ERROR), $path);
}

function newsroomPage(string $path, Editor $user, string $page = 'index'): mixed
{
    return devServerAnswer("result.{$path}", 'tools/call', ['name' => 'page-schema', 'arguments' => ['panel' => 'newsroom', 'resource' => 'articles', 'page' => $page, 'as' => (string) $user->id]]);
}

/** @param list<string> $publications */
function newsroomEditor(string $role = 'editor', array $publications = ['daily']): Editor
{
    $editor = Editor::query()->create(['name' => 'Ada Lovelace', 'email' => uniqid().'@example.com', 'password' => 'secret-password', 'role' => $role]);
    foreach ($publications as $slug) {
        $editor->publications()->attach(Publication::query()->forceCreate(['name' => 'The '.ucfirst($slug), 'slug' => $slug]));
    }

    return $editor;
}

it('lists the tools as every language does', function () {
    /** @var object{instructions: string, tools: list<object{name: string}>} $definition */
    $definition = json_decode((string) file_get_contents(__DIR__.'/../../../conformance/dev-mcp/server.json'), flags: JSON_THROW_ON_ERROR);

    expect(json_encode(devServerAnswer('result.tools', 'tools/list')))->toBe(json_encode($definition->tools))
        ->and(devServerAnswer('result.instructions', 'initialize'))->toBe($definition->instructions)
        ->and(devServerAnswer('result.serverInfo.name', 'initialize'))->toBe('halogen')
        ->and(json_encode(devServerAnswer('result.capabilities', 'initialize')))->toBe('{"tools":{"listChanged":false}}');
});

it('is in development alone', function () {
    Mcp::clearResolvedInstances();
    (new HalogenServiceProvider(app()))->boot();
    expect(app(Registrar::class)->getLocalServer('halogen'))->not->toBeNull()
        ->and(Artisan::all())->toHaveKey('halogen:mcp');

    foreach (['production', 'staging'] as $environment) {
        app()->detectEnvironment(fn (): string => $environment);
        app()->forgetInstance(Registrar::class);
        Mcp::clearResolvedInstances();
        (new HalogenServiceProvider(app()))->boot();
        expect(app(Registrar::class)->getLocalServer('halogen'))->toBeNull();

        // A host that registers the server itself serves nothing with it.
        expect(devServerAnswer('result.tools', 'tools/list'))->toBe([])
            ->and(devServerAnswer('result.instructions', 'initialize'))->toBe('The development server answers only where the application\'s environment is `local` or `testing`.')
            ->and(newsroomPage('structuredContent', newsroomEditor(publications: [$environment])))->toBeNull();
    }
    app()->detectEnvironment(fn (): string => 'testing');
});

it("reads a page under the user's default tenant, as their policy leaves it", function () {
    $editor = newsroomEditor();
    expect(newsroomPage('isError', $editor))->toBeFalse()
        ->and(newsroomPage('structuredContent.schema.slug', $editor))->toBe('articles');

    $refused = fn (Editor $user, string $page = 'index'): mixed => newsroomPage('content.0.text', $user, $page);
    $stringer = newsroomEditor('stringer', ['weekly']);
    $proofreader = newsroomEditor('proofreader', ['monthly']);
    $reader = newsroomEditor('reader', ['yearly']);
    $freelancer = newsroomEditor(publications: []);
    expect($refused($stringer))->toBe("The resource's policy doesn't let the user `{$stringer->id}` open its `index` page.")
        ->and($refused($proofreader, 'create'))->toBe("The resource's policy doesn't let the user `{$proofreader->id}` open its `create` page.")
        ->and($refused($reader))->toBe("The panel `newsroom` doesn't let the user `{$reader->id}` in.")
        ->and($refused($freelancer))->toBe("The user `{$freelancer->id}` has no tenant in the panel `newsroom`.");
});

it('describes a resource without a user, before its policy narrows it', function () {
    $described = fn (string $path): mixed => devServerAnswer("result.structuredContent.{$path}", 'tools/call', ['name' => 'describe-resource', 'arguments' => ['panel' => 'newsroom', 'resource' => 'articles']]);

    expect($described('schema.table.recordActions.*.name'))->toBe(['edit', 'delete', 'replicate', 'move'])
        ->and($described('widgets.0.place'))->toBe('header');
});

it('names no record in what it answers', function () {
    $user = newsroomEditor();
    $publication = $user->publications()->firstOrFail();
    Issue::query()->forceCreate(['publication_id' => $publication->id, 'title' => 'The kept issue']);

    foreach (['index', 'create', 'edit', 'view'] as $page) {
        $answer = (string) json_encode(newsroomPage('structuredContent', $user, $page));
        expect($answer)->toContain('"slug":"articles"')
            ->and(str_contains($answer, 'kept issue') || str_contains($answer, $publication->name) || str_contains($answer, $user->name))->toBeFalse($page);
    }
});

it("leaves the application as it was, and an error's words in its log", function () {
    $panels = app(DevelopedPanels::class);
    $user = newsroomEditor();
    $panels->pageSchema('newsroom', 'articles', 'index', (string) $user->id);
    $panels->describe('newsroom', 'articles');
    expect(fn () => $panels->pageSchema('newsroom', 'articles', 'index', '0'))->toThrow(Refusal::class);

    expect(Auth::hasUser())->toBeFalse()
        ->and(app()->bound(PanelDefinition::class))->toBeFalse()
        ->and(app(CurrentTenant::class)->get())->toBeNull()
        ->and(app(ResourceAccess::class)->allows(new IssueResource, 'create'))->toBeFalse();

    Schema::drop('publication_user');
    MigratedTables::$paths = [];
    expect(newsroomPage('content.0.text', $user))->toBe("The tool failed. The application's log has the error.");
});

it('answers for the code as it is by the call, in a process of its own', function () {
    $user = newsroomEditor();
    $inline = newsroomPage('structuredContent', $user);
    $commands = [];
    Process::fake(function (PendingProcess $process) use (&$commands) {
        [, , $command, $tool, $arguments] = (array) $process->command;
        $commands[] = $command;
        // The new process has none of its own.
        app()->offsetUnset(FreshProcess::class);
        Artisan::call($command, ['tool' => $tool, 'arguments' => $arguments]);

        return Process::result("The application says this as it starts.\n".Artisan::output());
    });

    app()->singleton(FreshProcess::class);
    expect(newsroomPage('structuredContent', $user))->toEqual($inline)
        ->and($commands)->toBe(['halogen:mcp-tool']);
    app()->singleton(FreshProcess::class);
    $reader = newsroomEditor('reader', ['yearly']);
    expect(newsroomPage('content.0.text', $reader))->toBe("The panel `newsroom` doesn't let the user `{$reader->id}` in.");
});

it("says that a tool failed where the application doesn't start", function () {
    Process::fake(fn () => Process::result(errorOutput: 'syntax error', exitCode: 255));
    app()->singleton(FreshProcess::class);

    expect(newsroomPage('content.0.text', newsroomEditor()))->toBe("The tool failed. The application's log has the error.");
});

it('works out no default of a user, whom it has none of', function () {
    $field = TextInput::make((new Columns(Editor::class))->name)->defaultUsing(fn (): string => throw new LogicException('No one asked.'));

    expect(Field::withholdingDefaults(fn (): mixed => $field->base()->default))->toBe('[defaultUsing]')
        ->and(fn () => $field->base())->toThrow(LogicException::class);
});
