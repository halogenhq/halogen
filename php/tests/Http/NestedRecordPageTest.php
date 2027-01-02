<?php

declare(strict_types=1);

use Halogen\Events\RecordUpdated;
use Halogen\Tests\AcademyTestCase;
use Halogen\Tests\Fixtures\Academy\Finish;
use Halogen\Tests\Fixtures\Academy\HandoutPage;
use Halogen\Tests\Fixtures\Academy\Lesson;
use Halogen\Tests\Fixtures\Academy\LessonResource;
use Halogen\Tests\Fixtures\Newsroom\Publication;
use Illuminate\Support\Facades\Event;

use function Pest\Laravel\from;
use function Pest\Laravel\get;
use function Pest\Laravel\patchJson;
use function Pest\Laravel\post;

uses(AcademyTestCase::class);

it('has a page of a nested resource\'s record under both, with the record\'s own pages beside it', function () {
    $forge = academy();
    [$rust, $go] = [course($forge), course($forge, 'Go')];
    lesson($go, 'intro', ['title' => 'Goroutines']);
    $lesson = lesson($rust);
    $list = "/academy/forge/courses/{$rust->id}/lessons";

    $props = wire(propsOf(get("{$list}/intro/handout"), 'PagesShowProps'));
    expect(data_get($props, 'record.title'))->toBe('Intro')
        ->and(data_get($props, 'page.slug'))->toBe("courses/{$rust->id}/lessons/intro/handout")
        ->and(data_get($props, 'breadcrumbs'))->toBe([
            ['title' => 'Courses', 'url' => '/academy/forge/courses'],
            ['title' => 'Rust', 'url' => "/academy/forge/courses/{$rust->id}"],
            ['title' => 'Lessons', 'url' => $list],
            ['title' => 'Intro', 'url' => "{$list}/intro"],
            ['title' => 'Handout'],
        ])
        ->and(data_get($props, 'subNavigation.*.url'))->toBe(["{$list}/intro/edit", "{$list}/intro/handout"])
        ->and(data_get($props, 'subNavigation.*.isActive'))->toBe([false, true])
        ->and($props['actionRecord'] ?? null)->toBe(['resource' => "courses/{$rust->id}/lessons", 'key' => 'intro', 'title' => 'Intro', 'modelLabel' => 'lesson']);
    expect(data_get(wire(propsOf(get("{$list}/intro/edit"), 'ResourcesEditProps')), 'subNavigation.*.url'))->toBe(["{$list}/intro/edit", "{$list}/intro/handout"])
        ->and(HandoutPage::url($lesson))->toBe(url("{$list}/intro/handout"));

    from("{$list}/intro/handout")->post("{$list}/intro/actions/finish", ['input' => []], ['X-Inertia' => 'true', 'X-Inertia-Version' => version('academy')])->assertRedirect("{$list}/intro/handout");
    expect($lesson->refresh()->done)->toBeTrue();
});

it('saves the nested record alone, with the file that its form takes', function () {
    Event::fake([RecordUpdated::class]);
    $forge = academy();
    [$rust, $go] = [course($forge), course($forge, 'Go')];
    [$lesson, $other] = [lesson($rust), lesson($go)];
    $page = "courses/{$rust->id}/lessons/intro/handout";

    $token = post('/academy/forge/uploads?page='.rawurlencode($page).'&field=handout', ['file' => sent(png())], ['Accept' => 'application/json'])->assertOk()->json('token');
    teach($page, ['title' => 'Ownership', 'handout' => $token], 'patch')->assertStatus(303)->assertRedirect("/academy/forge/{$page}");
    expect($lesson->refresh()->title)->toBe('Ownership')->and($lesson->handout)->toStartWith('handouts/')->and($other->refresh()->title)->toBe('Intro');
    Event::assertDispatched(fn (RecordUpdated $event): bool => $event->resource === LessonResource::class && $event->record->is($lesson));
});

it('has no page under a course that the lesson isn\'t of, that the user may not view or that is out of reach', function () {
    $forge = academy('intern');
    [$rust, $go] = [course($forge), course($forge, 'Go')];
    $lesson = lesson($rust);
    $at = function (int|string $course, string $slug = 'intro'): array {
        $path = "/academy/forge/courses/{$course}/lessons/{$slug}/handout";

        return [
            get($path)->getStatusCode(),
            patchJson($path, ['title' => 'Taken'])->getStatusCode(),
            post('/academy/forge/uploads?page='.rawurlencode("courses/{$course}/lessons/{$slug}/handout").'&field=handout', ['file' => sent(png())], ['Accept' => 'application/json'])->getStatusCode(),
        ];
    };
    get("/academy/forge/courses/{$rust->id}/lessons/intro/handout")->assertOk();
    expect($at($go->id))->toBe([404, 404, 404])->and($at('none'))->toBe([404, 404, 404])->and($at($rust->id, 'none'))->toBe([404, 404, 404]);

    $secret = course($forge, 'Secret', ['secret' => true]);
    lesson($secret);
    expect($at($secret->id))->toBe([403, 403, 403]);

    $foreign = course(Publication::query()->where('slug', 'anvil')->sole());
    lesson($foreign);
    expect($at($foreign->id))->toBe([404, 404, 404]);

    $gone = trashed($forge);
    lesson($gone);
    expect($at($gone->id))->toBe([404, 404, 404])->and(Lesson::query()->where('title', 'Taken')->exists())->toBeFalse()->and($lesson->refresh()->title)->toBe('Intro');
});

it('has a nested record\'s page in the test kit', function () {
    /** @var AcademyTestCase $this */
    $forge = academy();
    $course = course($forge);
    $lesson = lesson($course);
    $lessons = $this->panel('academy', $forge)->resource(LessonResource::class)->under($course);

    expect($lessons->page(HandoutPage::class, $lesson)->component)->toBe('Halogen/Pages/Show');
    $lessons->savePage(HandoutPage::class, $lesson, ['title' => 'Kit'])->assertRedirect();
    $lessons->callAction(Finish::class, $lesson);
    expect($lesson->refresh()->only('title', 'done'))->toBe(['title' => 'Kit', 'done' => true]);
});
