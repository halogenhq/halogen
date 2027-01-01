<?php

declare(strict_types=1);

use Halogen\Assistant\Assistant;
use Halogen\Assistant\AssistantProblems;
use Halogen\Http\ResourceActions;
use Halogen\Panel;
use Halogen\PanelResources;
use Halogen\Tests\ConversationTestCase;
use Halogen\Tests\Fixtures\Admin\PlainRenderer;
use Halogen\Tests\Fixtures\Newsroom\ArticleFigures;
use Halogen\Tests\Fixtures\Studio\PurgeCache;
use Halogen\Tests\MigratedTables;
use Illuminate\Support\Facades\Schema;
use Laravel\Ai\AiManager;

uses(ConversationTestCase::class);

afterEach(fn () => MigratedTables::$paths = []);

/** @return list<string> */
function assistantProblems(Panel $panel): array
{
    $definition = $panel->definition();

    return AssistantProblems::of($definition, PanelResources::build($definition, app()), app(ResourceActions::class));
}

it('reports what the assistant names and the panel lacks', function () {
    $assistant = Assistant::make()->provider('nobody')->visibleFor('no-such-gate')->shareScreensFor('share-screens')->action(PurgeCache::class)
        ->widget(ArticleFigures::class)->widget(ArticleFigures::make()->visibleFor('read-figures'));
    expect(assistantProblems(Panel::make('one')->accessFor('open-admin')->renderer(PlainRenderer::class)->assistant($assistant)))->toBe([
        'assistant(): '.PurgeCache::class.' is on no page of the panel and not in its user menu.',
        'assistant() asks for the ability [no-such-gate], which no gate has. Define it with `Gate::define()`.',
        'assistant() asks for the ability [share-screens], which no gate has. Define it with `Gate::define()`.',
        'assistant(): shareScreensFor() shares saved screens: add `screens()` to the panel, or drop it.',
        'assistant(): '.ArticleFigures::class.' and '.ArticleFigures::class.' are both [article-figures], by which a screen shows them. Drop one, or give it a `name()` of its own.',
        'assistant(): '.ArticleFigures::class.' asks for the ability [read-figures], which no gate has. Define it with `Gate::define()`.',
        "assistant(): the provider [nobody] can't answer: config/ai.php has no text provider of that name",
    ]);
    expect(assistantProblems(Panel::make('one')->accessFor('open-admin')->renderer(PlainRenderer::class)->screens()))->toBe(['screens() keeps what the assistant shows: add `assistant()`, or drop it.']);
});

it('boots without the provider\'s key, and has the doctor say so', function () {
    config(['ai.providers.openai.key' => '']);
    $panel = Panel::make('one')->accessFor('open-admin')->renderer(PlainRenderer::class)->assistant(Assistant::make()->provider('openai'));
    expect(assistantProblems($panel))->toBe([])
        ->and(AssistantProblems::unconfigured($panel->definition()))->toBe('assistant(): the provider [openai] can\'t answer: it has no key, so nobody sees it.');
    config(['ai.providers.openai.key' => 'secret']);
    app()->forgetInstance(AiManager::class);
    expect(AssistantProblems::unconfigured($panel->definition()))->toBeNull();
});

it('asks for the table of the screens where the panel keeps them', function () {
    $panel = Panel::make('one')->accessFor('open-admin')->renderer(PlainRenderer::class)->assistant(Assistant::make());
    Schema::drop('halogen_screens');
    expect(AssistantProblems::migrated($panel->definition()))->toBe([])
        ->and(AssistantProblems::migrated($panel->screens()->definition()))->toHaveCount(1);
});
