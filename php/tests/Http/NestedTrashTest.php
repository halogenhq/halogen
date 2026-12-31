<?php

declare(strict_types=1);

use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Eloquent\Relation;
use Halogen\Entries\Infolist;
use Halogen\Entries\TextEntry;
use Halogen\Form\Form;
use Halogen\Form\Repeater;
use Halogen\Form\TextInput;
use Halogen\GlobalSearch\GlobalSearch;
use Halogen\RelationManager;
use Halogen\Resource;
use Halogen\Table\Group;
use Halogen\Table\QueryBuilder;
use Halogen\Table\RelationshipConstraint;
use Halogen\Table\Sum;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use Halogen\Tests\AcademyTestCase;
use Halogen\Tests\Fixtures\Academy\Course;
use Halogen\Tests\Fixtures\Academy\CourseLessons;
use Halogen\Tests\Fixtures\Academy\CourseResource;
use Halogen\Tests\Fixtures\Academy\Exercise;
use Halogen\Tests\Fixtures\Academy\ExerciseResource;
use Halogen\Tests\Fixtures\Academy\Lesson;
use Halogen\Tests\Fixtures\Academy\LessonResource;
use Halogen\Tests\Fixtures\Newsroom\Publication;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Facades\Context;
use Illuminate\Support\Facades\Session;

use function Pest\Laravel\from;
use function Pest\Laravel\get;
use function Pest\Laravel\getJson;

uses(AcademyTestCase::class);

it('keeps the trash of a parent under its own URL', function () {
    $forge = academy('chief');
    [$course, $other] = [course($forge), course($forge, 'Go')];
    [$own, $theirs] = [exercise($course, isInTrash: true), exercise($other, isInTrash: true)];

    expect(data_get(wire(propsOf(get("/academy/forge/courses/{$course->id}/exercises?filter[trashed]=1"), 'ResourcesIndexProps')), 'records.data.*.id'))->toBe([$own->id]);
    foreach (['restore', 'force-delete'] as $action) {
        from('/')->postJson("/academy/forge/courses/{$course->id}/exercises/{$theirs->id}/actions/{$action}")->assertNotFound();
        teach("courses/{$course->id}/exercises/bulk-actions/{$action}?filter[trashed]=1", ['keys' => [(string) $theirs->id], 'input' => []]);
        expect(toasted())->toMatchArray(['status' => 'danger']);
        Session::forget('inertia.flash_data');
    }
    expect($theirs->fresh()?->trashed())->toBeTrue();

    teach("courses/{$course->id}/exercises/{$own->id}/actions/restore")->assertRedirect();
    expect($own->fresh()?->trashed())->toBeFalse();
});

it('takes a delete back under its parent, and not once that is in the trash', function () {
    $course = course(academy());
    $exercise = exercise($course);

    teach("courses/{$course->id}/exercises/{$exercise->id}/actions/delete")->assertRedirect("/academy/forge/courses/{$course->id}/exercises");
    $url = offeredByToast('restore');
    expect($url)->toBe("http://localhost/academy/forge/courses/{$course->id}/exercises/{$exercise->id}/actions/restore");

    $course->delete();
    from('/')->postJson($url)->assertNotFound();
    $course->restore();
    from('/')->post($url)->assertRedirect();
    expect($exercise->fresh()?->trashed())->toBeFalse();
});

it('hands the inputs that no record holds to the resource, and leads a create where it says', function () {
    $course = course(academy());

    teach("courses/{$course->id}/exercises", ['title' => 'Scales', 'remind' => 'perhaps'])->assertSessionHasErrors('remind');
    expect(Context::get('reminded'))->toBeNull();
    teach("courses/{$course->id}/exercises", ['title' => 'Scales']);
    $exercise = Exercise::query()->sole();
    teach("courses/{$course->id}/exercises/{$exercise->id}", ['title' => 'Chords', 'remind' => false], 'patch');
    teach("courses/{$course->id}/exercises/{$exercise->id}", ['title' => 'Chords'], 'patch');

    expect(Context::get('reminded'))->toBe([['Scales', true, ['remind' => true]], ['Chords', false, ['remind' => false]]]);
    $created = teach("courses/{$course->id}/exercises", ['title' => 'Arpeggios']);
    expect(Exercise::query()->where('title', 'Arpeggios')->sole()->id)->toBe((int) basename((string) $created->headers->get('Location')));
    teach("courses/{$course->id}/exercises?_another=1", ['title' => 'Trills'])->assertRedirect("/academy/forge/courses/{$course->id}/exercises/create");
});

it('hands them to the writes that a resource replaces', function () {
    app()->instance(ExerciseResource::class, new class extends ExerciseResource
    {
        public function createRecord(Model $exercise, array $inputs): Model
        {
            Context::push('written', $inputs);

            return parent::createRecord($exercise, $inputs);
        }

        public function saveRecord(Model $exercise, array $inputs): void
        {
            Context::push('written', $inputs);
            parent::saveRecord($exercise, $inputs);
        }
    });
    $course = course(academy());

    teach("courses/{$course->id}/exercises", ['title' => 'Scales', 'remind' => false]);
    $exercise = Exercise::query()->sole();
    teach("courses/{$course->id}/exercises/{$exercise->id}", ['title' => 'Chords', 'remind' => true], 'patch');
    teach("courses/{$course->id}/exercises/{$exercise->id}", ['title' => 'Arpeggios'], 'patch');

    expect(Context::get('written'))->toBe([['remind' => false], ['remind' => true], []])
        ->and($exercise->refresh()->title)->toBe('Arpeggios');
});

it('names the record in the trash that another belongs to, where it was shown before', function () {
    $forge = academy();
    [$rust, $gone, $kept] = [course($forge), trashed($forge, 'Gone'), course($forge, 'Kept')];
    app()->bind(CourseLessons::class, fn () => new /** @extends RelationManager<Course, Lesson> */ class extends RelationManager
    {
        public function relationship(Columns $course): Relation
        {
            return $course->lessons;
        }

        public function form(Columns $lesson): Form
        {
            return Form::make([]);
        }

        public function table(Columns $lesson): Table
        {
            return Table::make([TextColumn::make($lesson->slug), TextColumn::relationship($lesson->companion->title)->searchable()->sortable()->urlToRelated()]);
        }
    });
    lesson($rust, 'a', ['companion_id' => $kept->id]);
    lesson($rust, 'b', ['companion_id' => $gone->id]);
    $rows = fn (string $query = ''): array => (array) data_get(wire(propsOf(get("/academy/forge/courses/{$rust->id}/edit?relation=lessons{$query}"), 'ResourcesEditProps')), 'relationManager:lessons.records.data');

    expect(array_column($rows(), 'companion__title', 'slug'))->toBe(['a' => 'Kept', 'b' => 'Gone'])
        ->and(array_column($rows('&lessons[sort]=companion__title'), 'slug'))->toBe(['b', 'a'])
        ->and(array_column($rows('&lessons[search]=Gone'), 'slug'))->toBe(['b']);
});

it('groups, sums, filters and finds by the record in the trash that another belongs to', function () {
    $lesson = new Columns(Lesson::class);
    app()->instance(LessonResource::class, new /** @extends resource<Lesson> */ class extends Resource
    {
        protected string $model = Lesson::class;

        public function parentRelationship(Columns $lesson): Relation
        {
            return $lesson->course;
        }

        public function recordTitle(Columns $lesson): Column
        {
            return $lesson->title;
        }

        public function globalSearch(Columns $lesson): GlobalSearch
        {
            return GlobalSearch::make([$lesson->companion->title]);
        }

        public function form(Columns $lesson): Form
        {
            return Form::make([TextInput::make($lesson->title)]);
        }

        public function table(Columns $lesson): Table
        {
            return Table::make([TextColumn::make($lesson->title), TextColumn::make($lesson->position)->summarize(Sum::make())])
                ->groups([Group::relationship($lesson->companion->title)])->defaultGroup($lesson->companion->title)
                ->filters([QueryBuilder::make()->constraints([RelationshipConstraint::make($lesson->companion)])]);
        }
    });
    $forge = academy();
    [$rust, $gone, $kept] = [course($forge), trashed($forge, 'Gone'), course($forge, 'Kept')];
    foreach ([['kept', $kept, 1], ['alone', null, 2], ['gone', $gone, 4]] as [$slug, $companion, $position]) {
        lesson($rust, $slug, ['companion_id' => $companion?->id, 'position' => $position]);
    }
    $list = fn (string $operator = ''): array => wire(propsOf(get("/academy/forge/courses/{$rust->id}/lessons".($operator === '' ? '' : '?'.http_build_query(['filter' => ['builder' => [['constraint' => 'companion', 'operator' => $operator]]]]))), 'ResourcesIndexProps'));

    /** @var list<array{key: string|null, title: string|null, count: int, summaries: array{position: array{sum: int|string}}}> $groups */
    $groups = $list()['groups'];
    $found = array_map(fn (array $group): array => [$group['key'], $group['title'], $group['count'], (int) $group['summaries']['position']['sum']], $groups);
    expect($found)->toEqualCanonicalizing([[(string) $gone->id, 'Gone', 1, 4], [(string) $kept->id, 'Kept', 1, 1], [null, null, 1, 2]])
        ->and(data_get($list('is_filled'), 'records.data.*.title'))->toBe(['Gone', 'Kept'])
        ->and(data_get($list('is_filled.inverse'), 'records.data.*.title'))->toBe(['Alone'])
        ->and(data_get(getJson('/academy/forge/global-search?search=Gone')->assertOk()->json(), '*.results.*.title'))->toBe(['Gone']);
});

it('names no record in the trash of another tenant where the tenants share what belongs to it', function () {
    $forge = academy();
    $theirs = Publication::query()->where('slug', 'anvil')->sole();
    app()->instance(CourseResource::class, new class extends CourseResource
    {
        public function recordSubNavigation(): array
        {
            return [];
        }

        public function relationManagers(): array
        {
            return [];
        }
    });
    app()->instance(LessonResource::class, new /** @extends resource<Lesson> */ class extends Resource
    {
        protected string $model = Lesson::class;

        public function slug(): string
        {
            return 'lessons';
        }

        public function parentRelationship(Columns $lesson): Relation
        {
            return $lesson->course;
        }

        public function isScopedToTenant(): bool
        {
            return false;
        }

        public function form(Columns $lesson): Form
        {
            return Form::make([]);
        }

        public function table(Columns $lesson): Table
        {
            return Table::make([TextColumn::make($lesson->slug), TextColumn::relationship($lesson->companion->title)->searchable()->sortable()]);
        }

        public function infolist(Columns $lesson): Infolist
        {
            return Infolist::make([TextEntry::relationship($lesson->companion->title)]);
        }
    });
    $rust = course($forge);
    lesson($rust, 'ours', ['companion_id' => trashed($forge, 'Middle')->id]);
    lesson($rust, 'none');
    $lesson = lesson($rust, 'theirs');
    $rows = fn (string $query = ''): array => (array) data_get(wire(propsOf(get("/academy/forge/courses/{$rust->id}/lessons?{$query}"), 'ResourcesIndexProps')), 'records.data');
    $orders = fn (): array => array_map(fn (string $sort): array => array_column($rows("sort={$sort}"), 'slug'), ['companion__title', '-companion__title']);
    $unrelated = $orders();
    $entry = fn (string $slug): mixed => data_get(wire(propsOf(get("/academy/forge/courses/{$rust->id}/lessons/{$slug}"), 'ResourcesViewProps')), 'record.companion__title');

    foreach ([trashed($theirs, 'Aardvark'), course($theirs, 'Abacus'), trashed($theirs, 'Zebra')] as $foreign) {
        $lesson->update(['companion_id' => $foreign->id]);

        expect(array_column($rows('sort=slug'), 'companion__title', 'slug'))->toEqualCanonicalizing(['none' => null, 'ours' => 'Middle', 'theirs' => null])
            ->and($rows("search={$foreign->title}"))->toBe([])
            ->and($orders())->toBe($unrelated)
            ->and($entry('theirs'))->toBeNull();
    }
    expect(array_column($rows('search=Middle'), 'slug'))->toBe(['ours'])->and($entry('ours'))->toBe('Middle');
});

it('counts an item that a save moves to the trash among the taken values', function () {
    app()->instance(CourseResource::class, new class extends CourseResource
    {
        public function form(Columns $course): Form
        {
            return Form::make([
                TextInput::make($course->title)->required(),
                Repeater::hasMany($course->exercises, fn (Columns $exercise): array => [TextInput::make($exercise->title)->unique()]),
            ]);
        }
    });
    $course = course(academy('chief'));
    $scales = exercise($course);
    $save = fn (string $title) => from('/')->patchJson("/academy/forge/courses/{$course->id}", ['title' => $course->title, 'exercises' => [['title' => $title]]]);

    $save('Scales')->assertJsonValidationErrors('exercises.0.title');
    $save('Chords')->assertRedirect();
    expect($scales->refresh()->trashed())->toBeTrue();
});
