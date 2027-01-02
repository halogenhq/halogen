<?php

declare(strict_types=1);

use Halogen\Collaboration\CollaborationProblems;
use Halogen\Discussions\DiscussionReason;
use Halogen\Panel;
use Halogen\PanelResources;
use Halogen\Tests\BureauTestCase;
use Halogen\Tests\Fixtures\Admin\PlainRenderer;
use Halogen\Tests\Fixtures\Bureau\DispatchResource;
use Halogen\Tests\Fixtures\Bureau\WirePage;

uses(BureauTestCase::class);

/** @return list<string> */
function sharedProblems(Panel $panel): array
{
    $definition = $panel->definition();

    return array_map(fn (string $problem): string => str_replace('Halogen\Tests\Fixtures\Bureau\\', '', $problem), CollaborationProblems::of($definition, PanelResources::build($definition, app())));
}

it('lists what a discussion and a collaborative editor lack', function () {
    $panel = fn (): Panel => Panel::make('faulty')->renderer(PlainRenderer::class)->accessFor('open-admin')->resources([DispatchResource::class])->pages([WirePage::class])->broadcasting();

    expect(sharedProblems($panel()->discussionMail(DiscussionReason::Reply)))->toBe([
        'discussionMail() emails what a discussion tells: add discussions() to the [faulty] panel.',
        'DispatchResource has discussions, which the panel keeps nowhere: add discussions() to the [faulty] panel.',
        'DispatchResource: RichEditor [body] is collaborative, and the panel keeps no drafts: add collaborationDrafts() to the [faulty] panel.',
        'WirePage has discussions, which the panel keeps nowhere: add discussions() to the [faulty] panel.',
    ])
        ->and(sharedProblems($panel()->discussionMutes())[0])->toBe('discussionMutes() keeps what users mute in the discussions: add discussions() to the [faulty] panel.')
        ->and(sharedProblems($panel()->discussions()->collaborationDrafts()))->toBe(['discussions() tells a user of a message under the bell: add databaseNotifications() to the [faulty] panel.'])
        ->and(sharedProblems($panel()->databaseNotifications()->discussions()->collaborationDrafts()))->toBe([]);
});

it('asks for the broadcasts that an editor is shared over', function () {
    $panel = Panel::make('faulty')->renderer(PlainRenderer::class)->accessFor('open-admin')->resources([DispatchResource::class])->databaseNotifications()->discussions()->collaborationDrafts();

    expect(sharedProblems($panel))->toBe(['DispatchResource: RichEditor [body] is collaborative, which its editors share over a broadcast: add broadcasting() to the [faulty] panel.']);
});

it('keeps a draft for a day at least', function () {
    Panel::make('faulty')->collaborationDraftRetention(0);
})->throws(InvalidArgumentException::class);
