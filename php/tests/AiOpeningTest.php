<?php

declare(strict_types=1);

use Halogen\Ai\AiAccess;
use Halogen\Ai\ProgramOperation;
use Halogen\Doctor\Checkup;
use Halogen\Doctor\Finding;
use Halogen\Eloquent\Columns;
use Halogen\InvalidDeclarations;
use Halogen\Mcp\Mcp;
use Halogen\Panel;
use Halogen\PanelChecks;
use Halogen\PanelProvider;
use Halogen\PanelResources;
use Halogen\Resource;
use Halogen\ResourceAdditions;
use Halogen\Tests\AcademyTestCase;
use Halogen\Tests\Fixtures\Academy\CourseResource;
use Halogen\Tests\Fixtures\Academy\LessonResource;
use Halogen\Tests\Fixtures\Admin\PlainRenderer;
use Halogen\Tests\Fixtures\Newsroom\Publication;
use Halogen\Tests\Fixtures\Newsroom\StaffResource;
use Halogen\Tests\Fixtures\Newsroom\TagResource;
use Halogen\Tests\Fixtures\Plugins\Redirects;

uses(AcademyTestCase::class);

function panelWithAi(): Panel
{
    return Panel::make('open')->renderer(PlainRenderer::class)->accessFor('open-admin')->tenant(Publication::class)->filesDisk('local')
        ->accessTokens()->mcp(Mcp::make());
}

/** @return array<string, AiAccess> What each resource opens to AI, by slug. */
function openedToAi(Panel $panel): array
{
    $opened = [];
    foreach (PanelResources::build($panel->definition(), app()) as $resource) {
        $opened[$resource->lens() === null ? $resource->slug() : "{$resource->slug()}/{$resource->lens()->name}"] = $resource->resolveAi();
    }

    return array_filter($opened, fn (AiAccess $access): bool => $access->isOpen());
}

/** @return class-string<\Halogen\Resource<*>> A resource of the tags that declares `$access`. */
function tagsOpening(AiAccess $access): string
{
    $tags = new class extends TagResource
    {
        public static AiAccess $access;

        public function ai(Columns $columns): AiAccess
        {
            return self::$access;
        }
    };
    $tags::$access = $access;

    return $tags::class;
}

/**
 * @param  class-string<\Halogen\Resource<*>>  $resource
 * @param  (Closure(\Halogen\Resource<*>, ResourceAdditions): mixed)|null  $add
 */
function pluginAdding(string $resource, ?Closure $add = null): Redirects
{
    return new Redirects(also: fn (Panel $panel) => $panel->resources([$resource])->resourcesUsing($add ?? fn () => null));
}

it('opens a resource to AI once its ai() says so', function () {
    $opened = openedToAi(panelWithAi()->resources([CourseResource::class, LessonResource::class, tagsOpening(AiAccess::read()->create())]));

    expect(array_keys($opened))->toBe(['tags'])->and($opened['tags']->opens(ProgramOperation::Create))->toBeTrue();
});

it('opens the reads of every resource that says nothing when the application does, nested ones and lenses too', function () {
    $opened = openedToAi(panelWithAi()->resources([CourseResource::class, LessonResource::class, tagsOpening(AiAccess::none())])
        ->resourcesUsing(fn (Resource $resource, ResourceAdditions $additions) => $additions->openToAi()));

    expect(array_keys($opened))->toBe(['courses', 'lessons', 'courses/open-courses', 'courses/by-length'])
        ->and($opened['lessons']->opens(ProgramOperation::View))->toBeTrue()
        ->and($opened['lessons']->opens(ProgramOperation::Update))->toBeFalse();
});

it("keeps a plugin's resource closed until the application opens it, as the plugin offers it", function () {
    $offered = tagsOpening(AiAccess::read()->update());
    $panel = fn (): Panel => panelWithAi()->resources([StaffResource::class])->plugins([pluginAdding($offered)]);

    expect(openedToAi($panel()))->toBe([]);

    $opened = openedToAi($panel()->resourcesUsing(fn (Resource $resource, ResourceAdditions $additions) => $resource->slug() === 'tags' ? $additions->openToAi() : null));

    expect(array_keys($opened))->toBe(['tags'])->and($opened['tags']->opens(ProgramOperation::Update))->toBeTrue();
});

it('refuses a plugin that opens the resources itself', function () {
    $panel = panelWithAi()->resources([StaffResource::class])->plugins([pluginAdding(TagResource::class, fn (Resource $resource, ResourceAdditions $additions) => $additions->openToAi())]);
    $definition = $panel->definition();

    expect(openedToAi($panel))->toBe([])
        ->and(fn () => app(PanelChecks::class)->run($definition, PanelResources::build($definition, app())))
        ->toThrow(InvalidDeclarations::class, 'plugins(): [redirects] calls openToAi() in its resourcesUsing(), which only the application may');
});

it('tells the doctor of a panel whose resources are all closed to AI', function () {
    $panel = fn (string $id): Panel => Panel::make($id)->renderer(PlainRenderer::class)->accessFor('open-admin')->filesDisk('local')->accessTokens()->mcp(Mcp::make())->resources([StaffResource::class]);
    foreach ([$panel('closed'), $panel('opened')->resourcesUsing(fn (Resource $resource, ResourceAdditions $additions) => $additions->openToAi())] as $one) {
        app()->register(new class(app(), $one) extends PanelProvider
        {
            public function __construct($app, private readonly Panel $panel)
            {
                parent::__construct($app);
            }

            public function panel(): Panel
            {
                return $this->panel;
            }
        }, force: true);
    }
    $findings = array_column(app(Checkup::class)->reports()['panels'], 'findings', 'id');
    $told = fn (string $panel): bool => array_any($findings[$panel], fn (Finding $finding): bool => ! $finding->isBlocker && str_starts_with($finding->text, 'Every resource of the panel is closed to AI'));

    expect($told('closed'))->toBeTrue()->and($told('opened'))->toBeFalse();
});
