<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Catalog;

use Halogen\Action\Definition;
use Halogen\Action\UrlAction;
use Halogen\Attributes\Slug;
use Halogen\CustomPage;
use Halogen\Tenancy\CurrentTenant;
use Halogen\Tests\Fixtures\Academy\Course;
use Illuminate\Http\Request;

/** A course in the catalog, which the policy of the course opens. */
#[Slug('catalog/{course}')]
final class EntryPage extends CustomPage
{
    public function ability(): string
    {
        return 'view';
    }

    public function component(): string
    {
        return 'Entry';
    }

    public function abilityModel(): string
    {
        return Course::class;
    }

    public function abilityRecord(Request $request): ?Course
    {
        return Course::query()->where('publication_id', app(CurrentTenant::class)->get()?->getKey())->whereKey($request->route('course'))->first();
    }

    public function where(): array
    {
        return ['course' => '[0-9]+'];
    }

    public function title(): string
    {
        return 'Course '.request()->route('course');
    }

    public function headerActions(): array
    {
        return [
            Certify::class,
            Certify::using(fn (Definition $action): Definition => $action->name('certificate')->downloads()),
            UrlAction::make('Syllabus')->url('https://example.com/syllabus')->visibleFor('restore'),
        ];
    }

    public function props(Request $request): array
    {
        return ['course' => $request->route('course'), 'enrolUrl' => self::handlerUrl('enrol'), 'tab' => $request->query('tab')];
    }

    public function handlers(): array
    {
        return ['enrol' => Enrol::class];
    }
}
