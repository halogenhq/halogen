<?php

declare(strict_types=1);

use Halogen\Panel;
use Halogen\PanelProvider;
use Halogen\Tests\Fixtures\Admin\PlainRenderer;
use Halogen\Tests\Fixtures\Newsroom\ArticleResource;
use Halogen\Tests\Fixtures\Newsroom\Editor;
use Halogen\Tests\Fixtures\Newsroom\Issue;
use Halogen\Tests\Fixtures\Newsroom\IssueResource;
use Halogen\Tests\Fixtures\Newsroom\Publication;
use Halogen\Tests\Fixtures\Newsroom\Series;
use Halogen\Tests\Fixtures\Newsroom\SeriesResource;
use Halogen\Tests\Fixtures\Newsroom\StaffResource;
use Halogen\Tests\Fixtures\Newsroom\TagResource;
use Halogen\Tests\Fixtures\Newsroom\VenueResource;
use Illuminate\Contracts\Foundation\Application;
use Illuminate\Support\Facades\Route;
use Illuminate\Testing\TestResponse;
use Symfony\Component\HttpFoundation\Response;

use function Pest\Laravel\actingAs;
use function Pest\Laravel\from;
use function Pest\Laravel\get;

function publication(string $slug): Publication
{
    return Publication::query()->forceCreate(['name' => 'The '.ucfirst($slug), 'slug' => $slug]);
}

function editor(Publication ...$publications): Editor
{
    $editor = Editor::query()->create(['name' => 'Ada Lovelace', 'email' => uniqid().'@example.com', 'password' => 'secret-password', 'role' => 'editor']);
    $editor->publications()->attach(array_map(fn (Publication $publication): int => $publication->id, $publications));

    return $editor;
}

function issue(Publication $publication, string $title): Issue
{
    return Issue::query()->create(['publication_id' => $publication->id, 'title' => $title]);
}

/** @return array{Issue, Issue, Editor, Publication} An issue of the open tenant, and one of a tenant that the editor has too. */
function twoIssues(string $role = 'editor'): array
{
    [$forge, $anvil] = [publication('forge'), publication('anvil')];
    $editor = editor($forge, $anvil);
    $editor->update(['role' => $role]);
    actingAs($editor);

    return [issue($forge, 'Spring'), issue($anvil, 'Theirs'), $editor, $forge];
}

/** @param array<string, mixed> $more */
function series(Issue $issue, string $title, array $more = []): Series
{
    return Series::query()->create(['publication_id' => $issue->publication_id, 'issue_id' => $issue->id, 'title' => $title, ...$more]);
}

/**
 * @param  array<string, mixed>  $input
 * @return TestResponse<Response>
 */
function relate(string $path, array $input = [], string $method = 'post', string $version = '*'): TestResponse
{
    return from('/newsroom/forge/issues')->json($method, "/newsroom/forge/{$path}", $input, ['Accept' => 'text/html', 'If-Match' => $version]);
}

/** @return array<string, mixed> */
function manager(string $url, string $name, string $page = 'Edit'): array
{
    /** @var array<string, mixed> */
    return data_get(wire(propsOf(get($url), "Resources{$page}Props")), "relationManager:{$name}");
}

/** @param Closure(Panel): mixed $set What the panel has beside its tenants and its resources. */
function tenantPanel(Closure $set, string $id = 'desk'): void
{
    app()->register(new class(app(), $set, $id) extends PanelProvider
    {
        /** @param Closure(Panel): mixed $set */
        public function __construct(Application $app, private readonly Closure $set, private readonly string $id)
        {
            parent::__construct($app);
        }

        public function panel(): Panel
        {
            $panel = Panel::make($this->id)->renderer(PlainRenderer::class)->accessFor('open-admin')->tenant(Publication::class)
                ->resources([ArticleResource::class, IssueResource::class, TagResource::class, VenueResource::class, StaffResource::class, SeriesResource::class]);
            ($this->set)($panel);

            return $panel;
        }
    });
    Route::getRoutes()->refreshNameLookups();
}
