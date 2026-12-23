<?php

declare(strict_types=1);

use Halogen\Action\AssociateAction;
use Halogen\Action\DissociateAction;
use Halogen\Action\DissociateBulkAction;
use Halogen\Action\EditAction;
use Halogen\Eloquent\Columns;
use Halogen\Schema\Status;
use Halogen\Tests\Fixtures\Newsroom\IssueResource;
use Halogen\Tests\Fixtures\Newsroom\IssueSeries;
use Halogen\Tests\Fixtures\Newsroom\Series;
use Halogen\Tests\Fixtures\Newsroom\SeriesResource;
use Halogen\Tests\Fixtures\Newsroom\SeriesTags;
use Halogen\Tests\Fixtures\Newsroom\Tag;
use Halogen\Tests\NewsroomTestCase;

uses(NewsroomTestCase::class);

it('works in a relation manager as its tab does, under a tenant', function () {
    /** @var NewsroomTestCase $this */
    [$issue, , , $forge] = twoIssues();
    $alpha = series($issue, 'Alpha');
    $free = Series::query()->create(['publication_id' => $forge->id, 'title' => 'Free']);
    $manager = $this->panel('newsroom', $forge)->resource(IssueResource::class)->relationManager(IssueSeries::class, $issue);
    $series = new Columns(Series::class);

    $manager->table()
        ->assertCanSeeTableRecords($alpha)->assertCanNotSeeTableRecords($free)
        ->assertHeaderActionVisible(AssociateAction::class)
        ->assertRecordActionVisible(DissociateAction::class, $alpha)
        ->assertBulkActionAllowed(DissociateBulkAction::class, $alpha)
        ->assertFormFieldVisible($series->title);
    $manager->viewTable()->assertHeaderActionHidden(AssociateAction::class)->assertRecordActionHidden(EditAction::class, $alpha);
    $manager->linkable(AssociateAction::class, 'free')->assertOk()->assertJsonPath('0.label', 'Free');

    $manager->associate([$free])->assertSaved()->assertNotified(Status::Success, 'Associated.');
    $manager->search('free')->table()->assertCanSeeTableRecords($free)->assertCanNotSeeTableRecords($alpha);
    $manager->callAction(DissociateAction::class, $free)->assertSaved();
    $manager->store(['title' => ''])->assertInvalid('title');
    $manager->store(['title' => 'Beta'])->assertSaved();
    $manager->edit($alpha)->assertOk()->assertJsonPath('record.title', 'Alpha');
    $manager->update($alpha, ['title' => 'Alpha 2'])->assertSaved();
    $manager->callBulkAction(DissociateBulkAction::class, [$alpha])->assertSaved();
    expect($alpha->refresh()->only('title', 'issue_id'))->toBe(['title' => 'Alpha 2', 'issue_id' => null])->and($free->refresh()->issue_id)->toBeNull();
});

it('attaches with the values of the join row', function () {
    /** @var NewsroomTestCase $this */
    [$issue, , , $forge] = twoIssues();
    $alpha = series($issue, 'Alpha');
    $tag = Tag::query()->create(['publication_id' => $forge->id, 'name' => 'Rust']);
    $manager = $this->panel('newsroom', $forge)->resource(SeriesResource::class)->relationManager(SeriesTags::class, $alpha);

    $manager->formState('name', ['name' => '#Rust'])->assertOk()->assertJsonPath('state.name', 'Rust');
    $manager->attach([$tag])->assertInvalid('source');
    $manager->attach([$tag], ['source' => 'desk'])->assertSaved();
    $manager->formState('name', ['name' => '#Rust'], $tag)->assertOk()->assertJsonPath('state.name', 'Rust');
    expect($alpha->tags()->withPivot('source')->firstOrFail()->pivot->source)->toBe('desk');
});

it('asks for the tenant of a panel that has some', function () {
    /** @var NewsroomTestCase $this */
    expect(fn () => $this->panel('newsroom'))->toThrow(LogicException::class, 'The [newsroom] panel has tenants: name one');
});
