<?php

declare(strict_types=1);

use Halogen\Eloquent\Columns;
use Halogen\Eloquent\Relation;
use Halogen\Events\RecordCreated;
use Halogen\Form\Form;
use Halogen\Form\Select;
use Halogen\Http\RecordWriter;
use Halogen\Panel;
use Halogen\PanelDefinition;
use Halogen\PanelResources;
use Halogen\Panels;
use Halogen\Resource;
use Halogen\ResourceRelationManager;
use Halogen\Schema\Operation;
use Halogen\Table\Board;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use Halogen\Table\TextInputColumn;
use Halogen\Tests\AcademyTestCase;
use Halogen\Tests\Fixtures\Academy\Course;
use Halogen\Tests\Fixtures\Academy\CourseLessons;
use Halogen\Tests\Fixtures\Academy\CourseResource;
use Halogen\Tests\Fixtures\Academy\Exercise;
use Halogen\Tests\Fixtures\Academy\ExerciseResource;
use Halogen\Tests\Fixtures\Academy\Lesson;
use Halogen\Tests\Fixtures\Academy\LessonResource;
use Halogen\Tests\Fixtures\Admin\PlainRenderer;
use Halogen\Tests\Fixtures\Newsroom\PressCluster;
use Halogen\Tests\Fixtures\Newsroom\Publication;
use Illuminate\Auth\Access\AuthorizationException;
use Illuminate\Database\Eloquent\ModelNotFoundException;
use Illuminate\Support\Facades\Event;
use Illuminate\Support\Facades\Exceptions;
use Illuminate\Support\Facades\Route as Routes;
use Illuminate\Testing\TestResponse;
use Symfony\Component\HttpFoundation\Response;

use function Pest\Laravel\from;
use function Pest\Laravel\get;
use function Pest\Laravel\post;

uses(AcademyTestCase::class);

/**
 * Asks every route of the nested resource for a record under a parent.
 *
 * @return array<string, int> The status of each by the route's name.
 */
function statusesUnder(Course $course, string $lesson = 'intro'): array
{
    $statuses = [];
    foreach (Routes::getRoutes()->getRoutes() as $route) {
        $name = (string) $route->getName();
        if (! str_starts_with($name, 'halogen.academy.courses.lessons.')) {
            continue;
        }
        $path = strtr($route->uri(), ['{tenant}' => 'forge', ...str_contains($route->uri(), '{grandparent}') ? ['{grandparent}' => (string) $course->id, '{parent}' => $lesson] : ['{parent}' => (string) $course->id], '{record}' => $lesson, '{field}' => 'companion_id', '{action}' => str_contains($name, 'bulk') ? 'delete' : 'finish', '{token}' => str_repeat('a', 40), '{key}' => '1', '{filter}' => 'x', '{block}' => 'x', '{import}' => str_repeat('0', 26), '{file}' => str_repeat('0', 26).'.csv']);
        $input = str_contains($name, 'bulk') ? ['keys' => [$lesson], 'input' => []] : ['title' => 'Changed', 'slug' => 'changed'];
        $statuses[substr($name, 32)] = teach(substr($path, strlen('academy/forge/')), $input, $route->methods()[0])->getStatusCode();
    }

    return $statuses;
}

/** @param Closure(Table): Table $table What the manager's table adds. */
function managedLessons(Closure $table): void
{
    $lesson = new Columns(Lesson::class);
    CourseLessons::$table = fn (): Table => $table(Table::make([TextColumn::make($lesson->title)]));
}

/** @return TestResponse<Response> */
function handOut(Course $course, string $query = ''): TestResponse
{
    return post("/academy/forge/uploads?resource=courses/{$course->id}/lessons&field=handout{$query}", ['file' => sent(png())], ['Accept' => 'application/json']);
}

it('lists the records of the parent in the URL, under its breadcrumbs and its tabs', function () {
    $forge = academy();
    [$rust, $go] = [course($forge), course($forge, 'Go')];
    lesson($rust);
    lesson($rust, 'traits', ['done' => true]);
    lesson($go, 'channels');

    $page = "/academy/forge/courses/{$rust->id}";
    $props = wire(propsOf(get("{$page}/lessons"), 'ResourcesIndexProps'));
    expect(data_get($props, 'records.data.*.title'))->toBe(['Intro', 'Traits'])
        ->and(data_get($props, 'resource.slug'))->toBe("courses/{$rust->id}/lessons")
        ->and(data_get($props, 'resource.breadcrumbs'))->toBe([['title' => 'Courses', 'url' => '/academy/forge/courses'], ['title' => 'Rust', 'url' => $page]])
        ->and(data_get($props, 'subNavigation.*.url'))->toBe([$page, "{$page}/edit", "{$page}/lessons", "{$page}/invite", "{$page}/outline"])
        ->and(data_get($props, 'subNavigation.*.isActive'))->toBe([false, false, true, false, false]);

    get("{$page}/lessons", ['X-Inertia' => 'true', 'X-Inertia-Version' => version('academy'), 'X-Inertia-Partial-Component' => 'Halogen/Resources/Index', 'X-Inertia-Partial-Data' => 'subNavigationBadges'])
        ->assertJsonPath('props.subNavigationBadges', ["{$page}/lessons" => ['label' => '1']]);
});

it('reports a badge of the nested pages that fails', function () {
    Exceptions::fake();
    $page = '/academy/forge/courses/'.course(academy())->id;
    Lesson::addGlobalScope('down', fn () => throw new RuntimeException('The lessons are down.'));

    get("{$page}/edit", ['X-Inertia' => 'true', 'X-Inertia-Version' => version('academy'), 'X-Inertia-Partial-Component' => 'Halogen/Resources/Edit', 'X-Inertia-Partial-Data' => 'subNavigationBadges'])
        ->assertOk()->assertJsonPath('props.subNavigationBadges', []);
    Exceptions::assertReported(RuntimeException::class);
})->after(fn () => Lesson::clearBootedModels());

it('finds a record under its own parent, whose slug another parent has too', function () {
    $forge = academy();
    [$rust, $go] = [course($forge), course($forge, 'Go')];
    [$one, $two] = [lesson($rust, attributes: ['title' => 'Why Rust']), lesson($go, attributes: ['title' => 'Why Go'])];

    foreach ([[$rust, 'Why Rust'], [$go, 'Why Go']] as [$course, $title]) {
        get("/academy/forge/courses/{$course->id}/lessons/intro/edit")->assertOk()->assertSee($title);
    }
    teach("courses/{$go->id}/lessons/intro", ['title' => 'Still Go', 'slug' => 'intro'], 'patch')->assertRedirect("/academy/forge/courses/{$go->id}/lessons/intro/edit");
    teach("courses/{$go->id}/lessons/intro/actions/finish");
    expect($one->refresh()->only('title', 'done'))->toBe(['title' => 'Why Rust', 'done' => false])
        ->and($two->refresh()->only('title', 'done'))->toBe(['title' => 'Still Go', 'done' => true]);
});

it('answers nothing of a record under another parent', function () {
    $forge = academy();
    [$rust, $go] = [course($forge), course($forge, 'Go')];
    $lesson = lesson($rust);

    $record = array_filter(statusesUnder($go), fn (string $name): bool => in_array($name, ['show', 'edit', 'update', 'record-view', 'action-modal', 'action-download'], true) || str_starts_with($name, 'record-action'), ARRAY_FILTER_USE_KEY);
    // A save goes back to what the user typed with a toast.
    expect(array_diff($record, [404]))->toBe(['update' => 303, 'record-action-option-form.store' => 302, 'record-action-option-form.update' => 303])->and($record)->toHaveCount(13);
    handOut($go, '&record=intro')->assertNotFound();
    teach("courses/{$go->id}/lessons/bulk-actions/delete", ['keys' => ['intro'], 'input' => []]);
    expect(toasted())->toMatchArray(['status' => 'danger']);
    teach("courses/{$go->id}/lessons/bulk-actions/delete", ['all' => true, 'input' => []]);
    expect($lesson->refresh()->title)->toBe('Intro');
});

it('opens no route under a parent that the user may not view', function () {
    $course = course(academy(), attributes: ['secret' => true]);
    lesson($course);

    $statuses = statusesUnder($course);
    expect(array_unique(array_values($statuses)))->toBe([403])->and(count($statuses))->toBeGreaterThan(30);
    handOut($course)->assertForbidden();
    expect(Lesson::query()->pluck('slug')->all())->toBe(['intro']);
});

it('opens no route under a parent out of reach', function (string $where) {
    $forge = academy('chief');
    $gone = $where === 'trash' ? trashed($forge) : course(Publication::query()->where('slug', $where)->sole());
    lesson($gone);

    expect(array_unique(array_values(statusesUnder($gone))))->toBe([404]);
    handOut($gone)->assertNotFound();
    expect(Lesson::query()->pluck('slug')->all())->toBe(['intro']);
})->with(['trash', 'anvil']);

it('leaves the list out of the tabs of a parent in the trash', function () {
    $course = trashed(academy('chief'));

    expect(data_get(wire(propsOf(get("/academy/forge/courses/{$course->id}"), 'ResourcesViewProps')), 'subNavigation'))->toHaveCount(2);
});

it('has no page without a parent', function () {
    academy();

    get('/academy/forge/lessons')->assertNotFound();
    get('/academy/forge/courses/lessons')->assertNotFound();
});

it('creates a record of the parent in the URL, whatever the request says', function () {
    Event::fake([RecordCreated::class]);
    $forge = academy();
    [$rust, $go] = [course($forge), course($forge, 'Go')];

    teach("courses/{$rust->id}/lessons", ['title' => 'Traits', 'slug' => 'traits', 'course_id' => $go->id])->assertRedirect("/academy/forge/courses/{$rust->id}/lessons/traits/edit");
    expect(Lesson::query()->sole()->course_id)->toBe($rust->id);
    Event::assertDispatched(RecordCreated::class, fn (RecordCreated $event): bool => $event->resource === LessonResource::class);
});

it('keeps an upload to the parent that took it', function () {
    $forge = academy();
    [$rust, $go] = [course($forge), course($forge, 'Go')];
    $token = handOut($rust)->assertOk()->json('token');

    teach("courses/{$go->id}/lessons", ['title' => 'Traits', 'slug' => 'traits', 'handout' => $token])->assertSessionHasErrors('handout');
    teach("courses/{$rust->id}/lessons", ['title' => 'Traits', 'slug' => 'traits', 'handout' => $token])->assertSessionHasNoErrors();
    expect(Lesson::query()->sole()->handout)->toStartWith('handouts/');
    foreach (["courses/{$go->id}", 'courses', "courses//{$rust->id}/lessons", "courses/{$rust->id}/lessons/lessons", 'lessons'] as $path) {
        post("/academy/forge/uploads?resource={$path}&field=handout&record=traits", ['file' => sent(png())], ['Accept' => 'application/json'])->assertNotFound();
    }
});

it('undoes a run under the parent that it ran under', function () {
    $forge = academy();
    [$rust, $go] = [course($forge), course($forge, 'Go')];
    $lesson = lesson($rust);

    teach("courses/{$rust->id}/lessons/intro/actions/finish");
    $url = offeredByToast('undo');
    from('/academy/forge/courses')->post(str_replace("courses/{$rust->id}/", "courses/{$go->id}/", $url))->assertNotFound();
    expect($lesson->refresh()->done)->toBeTrue();
    from('/academy/forge/courses')->post($url)->assertRedirect();
    expect($lesson->refresh()->done)->toBeFalse();
});

it('asks for the parent again as it writes', function () {
    $course = course(academy());
    get('/academy/forge/courses')->assertOk();
    $bound = app(PanelResources::class)->get(LessonResource::class);
    // As a request holds it, before another one hides or deletes the parent.
    $under = $bound->under($course);
    $create = fn () => app(RecordWriter::class)->create($under, fn (): array => ['title' => 'Late', 'slug' => 'late']);

    Course::query()->update(['secret' => true]);
    expect($create)->toThrow(AuthorizationException::class);
    Course::query()->update(['secret' => false]);
    $course->delete();
    expect($create)->toThrow(ModelNotFoundException::class)->and(Lesson::query()->count())->toBe(0);
});

it('names its pages with the parent', function () {
    $course = course(academy());
    $lesson = lesson($course);
    get('/academy/forge/courses')->assertOk();
    $page = "http://localhost/academy/forge/courses/{$course->id}/lessons";

    expect(LessonResource::indexUrl(parent: $course))->toBe($page)
        ->and(LessonResource::createUrl(['fill' => ['title' => 'Intro']], $course))->toBe("{$page}/create?fill%5Btitle%5D=Intro")
        ->and(LessonResource::viewUrl($lesson))->toBe("{$page}/intro")
        ->and(LessonResource::editUrl($lesson))->toBe("{$page}/intro/edit")
        ->and(fn () => LessonResource::indexUrl())->toThrow(LogicException::class, 'indexUrl(parent: $record)')
        ->and(fn () => LessonResource::indexUrl(parent: $lesson))->toThrow(LogicException::class, 'is under no');
});

it('reaches those of the parents in reach where no URL names one', function () {
    $forge = academy();
    lesson(course($forge), 'kept');
    lesson(trashed($forge, 'Gone'), 'gone');
    lesson(course(Publication::query()->where('slug', 'anvil')->sole(), 'Theirs'), 'theirs');
    get('/academy/forge/courses')->assertOk();

    expect(app(PanelResources::class)->get(LessonResource::class)->scopedQuery()->pluck('slug')->all())->toBe(['kept']);
});

it('gives a relation manager of the parent the nested pages', function () {
    $course = course(academy());
    lesson($course);

    $props = wire(propsOf(get("/academy/forge/courses/{$course->id}/edit?relation=lessons"), 'ResourcesEditProps'));
    expect(data_get($props, ['relationManager:lessons', 'resource', 'slug']))->toBe("courses/{$course->id}/lessons");
    teach("courses/{$course->id}/relations/lessons/intro/actions/finish");
    expect(offeredByToast('undo'))->toStartWith("http://localhost/academy/forge/courses/{$course->id}/lessons/undo/");
});

it('stays out of the sidebar and of what the panel creates anywhere', function () {
    academy();
    $page = (string) json_encode(pageOf(get('/academy/forge/courses')));

    expect($page)->not->toContain('lessons');
});

it('has its pages in the test kit', function () {
    /** @var AcademyTestCase $this */
    $forge = academy();
    $course = course($forge);
    lesson($course);

    $this->panel('academy', $forge)->resource(LessonResource::class)->under($course)->store(['title' => 'Traits', 'slug' => 'traits']);
    expect($course->lessons()->pluck('slug')->all())->toBe(['intro', 'traits']);
});

it('nests a resource in a panel without tenants', function () {
    $forge = academy();
    [$rust, $go] = [course($forge), course($forge, 'Go')];
    lesson($rust);
    lesson($go, 'channels');
    $courses = PanelResources::build(app(Panels::class)->get('academy'), app())[CourseResource::class];
    $lessons = new LessonResource;
    $lessons->nestIn($courses);
    app()->instance(PanelDefinition::class, Panel::make('school')->renderer(PlainRenderer::class)->accessFor('open-admin')->definition());

    expect(faults([$courses, $lessons], null))->not->toContain(LessonResource::class.': its records belong to a tenant')
        ->and($lessons->under($rust)->scopedQuery()->pluck('slug')->all())->toBe(['intro']);
});

it('refuses a nesting that has no pages of its own', function () {
    $courses = PanelResources::build(app(Panels::class)->get('academy'), app())[CourseResource::class];
    $nested = new /** @extends Halogen\Resource<Lesson> */ class extends Resource
    {
        protected string $model = Lesson::class;

        public function parentRelationship(Columns $lesson): Relation
        {
            return $lesson->course;
        }

        public function slug(): string
        {
            return 'edit';
        }

        public function isSimple(): bool
        {
            return true;
        }

        public function cluster(): string
        {
            return PressCluster::class;
        }

        public function form(Columns $lesson): Form
        {
            return Form::make([Select::relationship($lesson->course->title)]);
        }

        public function table(Columns $lesson): Table
        {
            return Table::make([]);
        }
    };
    $nested->nestIn($courses);

    expect(faults([$courses, $nested]))
        ->toContain("so it can't be simple.")
        ->toContain("so it can't join the cluster")
        ->toContain('has the slug [edit], which the panel has under a record of')
        ->toContain('writes the parent of a nested record, which the panel takes from the URL.')
        ->toContain(LessonResource::class." isn't nested under this resource.");
});

it('refuses a parent that the panel has no resource of', function () {
    $panel = Panel::make('school')->renderer(PlainRenderer::class)->accessFor('open-admin')->resources([LessonResource::class])->definition();

    expect(fn () => PanelResources::build($panel, app()))->toThrow(LogicException::class, 'and the panel has no resource of them');
});

it('writes a cell, moves a card and keeps an order under its own parent alone', function () {
    $lesson = new Columns(Lesson::class);
    LessonResource::$table = fn (): Table => Table::make([TextInputColumn::make($lesson->title)])
        ->defaultSort($lesson->position)->withoutPagination()->reorderable($lesson->position)->board(Board::relationship($lesson->companion->title));
    $forge = academy();
    [$rust, $go] = [course($forge), course($forge, 'Go')];
    [$one, $two, $theirs] = [lesson($rust, 'one', ['position' => 1]), lesson($rust, 'two', ['position' => 2]), lesson($go, 'three', ['position' => 9])];
    $write = fn (Course $parent, string $lesson, string $column, mixed $value): int => teach("courses/{$parent->id}/lessons/{$lesson}/columns/{$column}", ['value' => $value], 'patch')->getStatusCode();
    $reorder = fn (Course $parent, string ...$keys): int => teach("courses/{$parent->id}/lessons/reorderings", ['keys' => $keys])->getStatusCode();

    expect([$write($rust, 'one', 'title', 'Start'), $write($rust, 'one', 'companion_id', (string) $go->id), $reorder($rust, 'two', 'one')])->toBe([303, 303, 302])
        ->and($one->refresh()->only('title', 'companion_id', 'position'))->toBe(['title' => 'Start', 'companion_id' => $go->id, 'position' => 2])
        ->and($two->refresh()->position)->toBe(1);

    expect([$write($rust, 'three', 'title', 'Taken'), $write($rust, 'three', 'companion_id', (string) $rust->id), $reorder($rust, 'three', 'one')])->toBe([404, 404, 404])
        ->and($theirs->refresh()->only('title', 'companion_id', 'position'))->toBe(['title' => 'Three', 'companion_id' => null, 'position' => 9])
        ->and($one->refresh()->position)->toBe(2);

    $rust->delete();
    expect([$write($rust, 'one', 'title', 'Late'), $reorder($rust, 'one', 'two')])->toBe([404, 404])
        ->and($one->refresh()->only('title', 'position'))->toBe(['title' => 'Start', 'position' => 2]);
});

it('keeps cells, boards and orders to lists of their own', function (Closure $table) {
    managedLessons($table);
    expect(faults([new CourseResource, new LessonResource]))->toContain(CourseLessons::class.'::table(): a relation manager has no cell that writes, no board, no calendar and no order of its own.');

    $forge = academy('chief');
    $course = course($forge);
    [$one, $two] = [lesson($course, 'one', ['position' => 1]), lesson($course, 'two', ['position' => 2])];
    teach("courses/{$course->id}/relations/lessons/reorderings", ['keys' => ['two', 'one']])->assertMethodNotAllowed();
    teach("courses/{$course->id}/relations/lessons/one/columns/title", ['value' => 'Start'], 'patch')->assertMethodNotAllowed();
    expect([$one->refresh()->only('title', 'position'), $two->refresh()->position])->toBe([['title' => 'One', 'position' => 1], 2]);
})->with(function (): array {
    $lesson = new Columns(Lesson::class);

    return [
        'an order' => [fn (Table $table): Table => $table->defaultSort($lesson->position)->withoutPagination()->reorderable($lesson->position)],
        'a cell' => [fn (): Table => Table::make([TextInputColumn::make($lesson->title)])],
        'a board' => [fn (Table $table): Table => $table->board(Board::relationship($lesson->companion->title))],
    ];
});

it('leaves the cells, the layouts and the order of a nested list to its own page', function () {
    $lesson = new Columns(Lesson::class);
    LessonResource::$table = fn (): Table => Table::make([TextInputColumn::make($lesson->title)])
        ->defaultSort($lesson->position)->withoutPagination()->reorderable($lesson->position)->board(Board::relationship($lesson->companion->title));
    $course = course(academy('chief'));
    [$one, $two] = [lesson($course, 'one', ['position' => 1]), lesson($course, 'two', ['position' => 2])];
    app()->instance(CourseResource::class, $courses = new class extends CourseResource
    {
        public function relationManagers(): array
        {
            return [ResourceRelationManager::make(LessonResource::class)->eager()];
        }

        public function recordSubNavigation(): array
        {
            return [];
        }
    });
    expect(faults([$courses, new LessonResource]))->not->toContain('a relation manager has no cell');

    $table = data_get(wire(propsOf(get("/academy/forge/courses/{$course->id}/edit"), 'ResourcesEditProps')), 'relationManager:lessons.resource.table');
    expect($table)->not->toHaveKeys(['board', 'reorderable'])->and(data_get($table, 'columns.*.name'))->toBe(['title']);
    teach("courses/{$course->id}/relations/lessons/reorderings", ['keys' => ['two', 'one']])->assertMethodNotAllowed();
    teach("courses/{$course->id}/relations/lessons/one/columns/title", ['value' => 'Start'], 'patch')->assertMethodNotAllowed();
    teach("courses/{$course->id}/lessons/one/columns/title", ['value' => 'Start'], 'patch')->assertRedirect();
    expect([$one->refresh()->only('title', 'position'), $two->refresh()->position])->toBe([['title' => 'Start', 'position' => 1], 2]);
});

it('lists the nested records among the managers of their parent, as the nested list does', function () {
    $forge = academy();
    [$rust, $go] = [course($forge), course($forge, 'Go')];
    lesson($rust);
    lesson($go, 'channels');
    app()->instance(CourseResource::class, new class extends CourseResource
    {
        public function relationManagers(): array
        {
            return [ResourceRelationManager::make(LessonResource::class)->eager()->hiddenOn(Operation::View), ResourceRelationManager::make(ExerciseResource::class)];
        }

        // Its record pages are declared under the name of the class.
        public function recordSubNavigation(): array
        {
            return [];
        }
    });
    $props = wire(propsOf(get("/academy/forge/courses/{$rust->id}/edit"), 'ResourcesEditProps'));
    expect($props['relationManagers'])->toBe([['label' => 'Lessons', 'name' => 'lessons', 'icon' => 'book-open'], ['label' => 'Exercises', 'name' => 'exercises']])
        ->and(data_get($props, 'relationManager:lessons.resource.slug'))->toBe("courses/{$rust->id}/lessons")
        ->and(data_get($props, 'relationManager:lessons.records.data.*.title'))->toBe(['Intro'])
        ->and(data_get(wire(propsOf(get("/academy/forge/courses/{$rust->id}"), 'ResourcesViewProps')), 'relationManagers.*.name'))->toBe(['exercises']);

    // The trash stays on the nested list.
    Exercise::query()->create(['course_id' => $rust->id, 'title' => 'Scales'])->delete();
    $exercises = data_get(wire(propsOf(get("/academy/forge/courses/{$rust->id}/edit?relation=exercises"), 'ResourcesEditProps')), 'relationManager:exercises');
    expect(data_get($exercises, 'records.data'))->toBe([])->and(data_get($exercises, 'resource.table.filters'))->toBe([]);

    teach("courses/{$rust->id}/relations/lessons", ['title' => 'Traits', 'slug' => 'traits'])->assertSessionHasNoErrors();
    teach("courses/{$rust->id}/relations/lessons/intro", ['title' => 'Start', 'slug' => 'intro'], 'patch')->assertSessionHasNoErrors();
    teach("courses/{$rust->id}/relations/lessons/channels", ['title' => 'Taken', 'slug' => 'channels'], 'patch');
    teach("courses/{$rust->id}/relations/lessons/channels/actions/delete");
    expect($rust->lessons()->orderBy('title')->pluck('title')->all())->toBe(['Start', 'Traits'])->and($go->lessons()->pluck('title')->all())->toBe(['Channels']);
    teach("courses/{$rust->id}/relations/lessons/intro/actions/delete");
    expect($rust->lessons()->pluck('title')->all())->toBe(['Traits']);

    $token = handOut($rust)->assertSuccessful()->json('token');
    teach("courses/{$rust->id}/relations/lessons", ['title' => 'Macros', 'slug' => 'macros', 'handout' => $token])->assertSessionHasNoErrors();
    expect($rust->lessons()->where('slug', 'macros')->sole()->handout)->toStartWith('handouts/');

    become('proofreader');
    teach("courses/{$rust->id}/relations/lessons", ['title' => 'Closures', 'slug' => 'closures']);
    expect($rust->lessons()->count())->toBe(2);
});

it('creates no nested record on the page of its parent where the nested resource creates none', function () {
    $course = course(academy('chief'));
    app()->instance(ExerciseResource::class, new class extends ExerciseResource
    {
        public function hasCreatePage(): bool
        {
            return false;
        }
    });
    app()->instance(CourseResource::class, new class extends CourseResource
    {
        public function relationManagers(): array
        {
            return [ResourceRelationManager::make(ExerciseResource::class)->eager()];
        }

        public function recordSubNavigation(): array
        {
            return [];
        }
    });

    $exercises = data_get(wire(propsOf(get("/academy/forge/courses/{$course->id}/edit"), 'ResourcesEditProps')), 'relationManager:exercises');
    expect(data_get($exercises, 'resource.table.headerActions'))->toBe([]);
    teach("courses/{$course->id}/relations/exercises", ['title' => 'Scales']);
    expect(Exercise::query()->count())->toBe(0);
});

it('edits no nested record on the page of its parent where the nested resource edits none', function () {
    $course = course(academy('chief'));
    $exercise = Exercise::query()->create(['course_id' => $course->id, 'title' => 'Scales']);
    app()->instance(ExerciseResource::class, new class extends ExerciseResource
    {
        public function hasEditPage(): bool
        {
            return false;
        }

        public function table(Columns $exercise): Table
        {
            return Table::make([TextColumn::make($exercise->title)]);
        }
    });
    app()->instance(CourseResource::class, new class extends CourseResource
    {
        public function relationManagers(): array
        {
            return [ResourceRelationManager::make(ExerciseResource::class)->eager()];
        }

        public function recordSubNavigation(): array
        {
            return [];
        }
    });

    $exercises = data_get(wire(propsOf(get("/academy/forge/courses/{$course->id}/edit"), 'ResourcesEditProps')), 'relationManager:exercises');
    expect(data_get($exercises, 'resource.table.recordActions.0.group.*.name'))->toBe(['delete']);
    get("/academy/forge/courses/{$course->id}/relations/exercises/{$exercise->id}")->assertForbidden();
    teach("courses/{$course->id}/relations/exercises/{$exercise->id}", ['title' => 'Chords'], 'patch');
    expect($exercise->refresh()->title)->toBe('Scales');
});
