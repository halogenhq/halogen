<?php

declare(strict_types=1);

use Halogen\Events\RecordCreated;
use Halogen\Events\RecordUpdated;
use Halogen\Tests\FestivalTestCase;
use Halogen\Tests\Fixtures\Festival\Band;
use Halogen\Tests\Fixtures\Festival\Gig;
use Halogen\Tests\Fixtures\Festival\Hall;
use Halogen\Tests\Fixtures\Festival\Rider;
use Illuminate\Support\Carbon;
use Illuminate\Support\Facades\DB;
use Illuminate\Support\Facades\Event;
use Illuminate\Support\Facades\Session;
use Illuminate\Support\Facades\Storage;
use Illuminate\Testing\TestResponse;
use Symfony\Component\HttpFoundation\Response;

use function Pest\Laravel\actingAs;
use function Pest\Laravel\from;
use function Pest\Laravel\get;
use function Pest\Laravel\getJson;
use function Pest\Laravel\patchJson;
use function Pest\Laravel\post;
use function Pest\Laravel\postJson;

uses(FestivalTestCase::class);

beforeEach(fn () => actingAs(user('editor')));

/** @param array<string, mixed> $attributes */
function hall(array $attributes = []): Hall
{
    return Hall::query()->create(['name' => 'Roundhouse', 'email' => 'desk@roundhouse.test', ...$attributes])->refresh();
}

/** @param array<string, mixed> $attributes */
function gig(array $attributes = []): Gig
{
    return Gig::query()->create(['title' => 'Opening night', 'hall_id' => $attributes['hall_id'] ?? hall()->id, ...$attributes])->refresh();
}

/** @return array<array-key, mixed> The props of the edit page. */
function gigPage(Gig $gig): array
{
    return (array) json_decode((string) json_encode(propsOf(get("/festival/gigs/{$gig->id}/edit"), 'ResourcesEditProps')), associative: true);
}

/** @return list<string> The layouts over a related record that the page shows, by name. */
function layoutsOf(Gig $gig): array
{
    /** @var list<string> */
    return array_values(array_filter((array) data_get(gigPage($gig), 'resource.form.components.*.relationship.name')));
}

/**
 * @param  array<string, mixed>  $input
 * @return TestResponse<Response>
 */
function saveGig(Gig $gig, array $input, string $version = '*'): TestResponse
{
    return patchJson("/festival/gigs/{$gig->id}", ['title' => $gig->title, ...$input], ['If-Match' => $version]);
}

describe('the form', function () {
    it('starts with the values of the related records', function () {
        $gig = gig();
        Rider::query()->create(['gig_id' => $gig->id, 'contact' => 'Ada', 'needs' => [['name' => 'XLR']]]);
        $page = gigPage($gig);

        expect(data_get($page, 'record.hall'))->toBe(['id' => $gig->hall_id, 'name' => 'Roundhouse', 'email' => 'desk@roundhouse.test', 'band_id' => null, 'plan' => null])
            ->and(data_get($page, 'record.promoter'))->toBeNull()
            ->and(data_get($page, 'record.rider'))->toBe(['id' => 1, 'contact' => 'Ada', 'needs' => [['name' => 'XLR']]])
            ->and(data_get($page, 'resource.form.components.1.relationship'))->toBe(['key' => 'id', 'label' => 'Hall', 'name' => 'hall'])
            ->and(data_get($page, 'resource.form.components.2.label'))->toBe('Promoter')
            ->and(data_get($page, 'resource.form.components.3.relationship.label'))->toBe('Technical rider');
    });

    it('creates and edits an option of the related record', function () {
        expect(shownFields(data_get(gigPage(gig()), 'resource.form.components.1.children'))['band_id'])->toMatchArray(['createOptionForm' => true, 'editOptionForm' => true]);
        $url = '/festival/gigs/fields/hall.band_id/option-form';

        getJson($url)->assertOk()->assertJsonPath('heading', 'Create band');
        postJson($url, ['name' => 'Muse'])->assertStatus(302);
        $band = Band::query()->sole();
        expect(Session::get('inertia.flash_data.option'))->toBe(['label' => 'Muse', 'value' => (string) $band->id]);
        patchJson("{$url}/{$band->id}", ['name' => 'Blur'])->assertStatus(302);
        expect($band->refresh()->name)->toBe('Blur');
    });

    it('names the options and the files of the related record by their places', function () {
        $band = Band::query()->create(['name' => 'Muse']);
        $path = kept('plans', 'a', 'png');
        Storage::disk('local')->put($path, png());
        $gig = gig(['hall_id' => hall(['band_id' => $band->id, 'plan' => $path])->id]);
        $page = gigPage($gig);

        expect(data_get($page, ['optionLabels', 'hall.band_id']))->toBe([['label' => 'Muse', 'value' => (string) $band->id]])
            ->and(array_keys((array) data_get($page, ['fileUrls', 'hall.plan'])))->toBe([$path])
            ->and(array_keys((array) data_get($page, ['fileDetails', 'hall.plan'])))->toBe([$path]);
        getJson('/festival/gigs/fields/hall.band_id/options?search=mu')->assertOk()->assertJsonPath('0.label', 'Muse');
    });

    it('answers a live field of the related record, which has the form around it too', function () {
        $answer = postJson('/festival/gigs/form-state', ['field' => 'hall.name', 'action' => 'create', 'state' => ['title' => 'Gig', 'hall' => ['name' => 'Fabric']]])->assertOk();

        expect($answer->json('state'))->toBe(['hall.email' => 'fabric@halls.test', 'title' => 'Gig at Fabric']);
    });
});

describe('a create', function () {
    it('writes the related records with the record', function () {
        Event::fake([RecordCreated::class]);
        postJson('/festival/gigs', [
            'title' => 'Launch', 'hall' => ['name' => ' Fabric ', 'email' => 'desk@fabric.test', 'id' => 99, 'created_at' => '2000-01-01', 'door_code' => '1234'],
            'promoter' => ['name' => 'Muse'], 'rider' => ['contact' => 'Ada', 'gig_id' => 99, 'needs' => [['name' => 'XLR', 'x' => 1]]],
        ])->assertRedirect();

        $gig = Gig::query()->sole();
        expect($gig->hall?->only('id', 'name', 'email', 'door_code'))->toBe(['id' => 1, 'name' => 'Fabric', 'email' => 'desk@fabric.test', 'door_code' => null])
            ->and($gig->hall?->getAttribute('created_at'))->not->toEqual(Carbon::parse('2000-01-01'))
            ->and($gig->promoter?->name)->toBe('Muse')
            ->and($gig->rider?->only('contact', 'needs'))->toBe(['contact' => 'Ada', 'needs' => [['name' => 'XLR']]]);
        Event::assertDispatched(RecordCreated::class, fn (RecordCreated $event): bool => data_get($event->changes, 'hall.name') === 'Fabric');
    });

    it('needs what each related record needs, at the place of the field', function (array $input, array $errors) {
        hall();
        postJson('/festival/gigs', ['title' => 'Launch', 'promoter' => ['name' => 'Muse'], 'rider' => ['contact' => 'Ada'], ...$input])->assertUnprocessable()->assertJsonValidationErrors($errors);

        expect(Gig::query()->count() + Band::query()->count())->toBe(0);
    })->with([
        'nothing' => [[], ['hall.name', 'hall.email']],
        'null' => [['hall' => null], ['hall.name', 'hall.email']],
        'an empty record' => [['hall' => []], ['hall.name', 'hall.email']],
        'a list' => [['hall' => [['name' => 'A', 'email' => 'a@a.test']]], ['hall']],
        'a text' => [['hall' => 'Fabric'], ['hall']],
        'a value that another record has' => [['hall' => ['name' => 'A', 'email' => 'desk@roundhouse.test']], ['hall.email']],
        'an item of a list in it' => [['hall' => ['name' => 'A', 'email' => 'a@a.test'], 'rider' => ['contact' => 'Ada', 'needs' => [['name' => '']]]], ['rider.needs.0.name']],
    ]);

    it('writes none of them where one fails', function () {
        Rider::creating(fn () => throw new RuntimeException('No rider.'));
        postJson('/festival/gigs', ['title' => 'Launch', 'hall' => ['name' => 'Fabric', 'email' => 'a@a.test'], 'promoter' => ['name' => 'Muse'], 'rider' => ['contact' => 'Ada']])->assertServerError();
        Rider::flushEventListeners();

        expect(Gig::query()->count() + Hall::query()->count() + Band::query()->count())->toBe(0);
    });

    it('leaves out a related record that a condition hides', function () {
        postJson('/festival/gigs', ['title' => 'An acoustic set', 'hall' => ['name' => 'Fabric', 'email' => 'a@a.test'], 'promoter' => ['name' => 'Muse'], 'rider' => ['contact' => '']])->assertRedirect();

        expect(Gig::query()->sole()->rider)->toBeNull();
    });

    it('is refused where the record needs a related one that the user may not create', function () {
        actingAs(user('proofreader', 'joan@example.com'));
        getJson('/festival/gigs/create')->assertForbidden();
        postJson('/festival/gigs', ['title' => 'Launch', 'hall' => ['name' => 'Fabric', 'email' => 'a@a.test'], 'promoter' => ['name' => 'Muse'], 'rider' => ['contact' => 'Ada']])->assertForbidden();

        expect(Hall::query()->count() + Gig::query()->count() + Band::query()->count())->toBe(0);
        get('/festival/gigs')->assertOk();
    });
});

describe('an update', function () {
    it('changes the related record that the record has, and no other', function () {
        $other = hall(['name' => 'Fabric', 'email' => 'desk@fabric.test']);
        $gig = gig();
        Event::fake([RecordUpdated::class]);
        saveGig($gig, ['hall' => ['id' => $gig->hall_id, 'name' => 'Round House', 'email' => 'desk@roundhouse.test']])->assertRedirect();

        expect($gig->refresh()->hall?->name)->toBe('Round House')->and($other->refresh()->name)->toBe('Fabric')->and(Hall::query()->count())->toBe(2);
        Event::assertDispatched(RecordUpdated::class, fn (RecordUpdated $event): bool => array_keys($event->changes) === ['hall']);
    });

    it('creates one where there is none, and writes none that the browser leaves out', function () {
        $gig = gig();
        saveGig($gig, ['promoter' => null, 'rider' => null])->assertRedirect();
        expect($gig->refresh()->promoter_id)->toBeNull()->and(Rider::query()->count())->toBe(0);

        saveGig($gig, ['promoter' => ['name' => 'Muse'], 'rider' => ['contact' => 'Ada']])->assertRedirect();
        expect($gig->refresh()->promoter?->name)->toBe('Muse')->and($gig->rider?->contact)->toBe('Ada');

        saveGig($gig, ['promoter' => null, 'rider' => null])->assertRedirect();
        expect(Band::query()->count() + Rider::query()->count())->toBe(2)->and($gig->refresh()->promoter_id)->not->toBeNull();
    });

    it('writes nothing over a related record that another save put in the place of the first', function () {
        $gig = gig();
        $first = $gig->hall_id;
        $gig->update(['hall_id' => hall(['name' => 'Fabric', 'email' => 'desk@fabric.test'])->id]);
        // The first one's own address is taken, by itself.
        saveGig($gig, ['title' => 'Changed', 'hall' => ['id' => $first, 'name' => 'Mine', 'email' => 'desk@roundhouse.test']])
            ->assertRedirect()->assertSessionHas('inertia.flash_data.conflict.theirs.hall.name', 'Fabric');

        expect($gig->refresh()->title)->toBe('Opening night')->and(Hall::query()->pluck('name')->all())->toBe(['Roundhouse', 'Fabric']);
    });

    it('tells of a change of the related record since the page opened', function () {
        $gig = gig();
        $version = data_get(gigPage($gig), 'record.$version');
        assert(is_string($version));
        $gig->hall?->update(['name' => 'Theirs']);
        saveGig($gig, ['hall' => ['id' => $gig->hall_id, 'name' => 'Mine', 'email' => 'desk@roundhouse.test']], $version)
            ->assertRedirect()->assertSessionHas('inertia.flash_data.conflict.theirs.hall.name', 'Theirs');

        expect(Hall::query()->sole()->name)->toBe('Theirs');
    });

    it('stores the uploads of the related record, and deletes what they replace', function () {
        $old = kept('plans', 'a', 'png');
        Storage::disk('local')->put($old, png());
        $gig = gig(['hall_id' => hall(['plan' => $old])->id]);
        $token = post("/festival/uploads?resource=gigs&field=hall.plan&record={$gig->id}", ['file' => sent(png(), 'plan.png')], ['Accept' => 'application/json'])->assertOk()->json('token');
        $hall = ['id' => $gig->hall_id, 'name' => 'Roundhouse', 'email' => 'desk@roundhouse.test'];
        saveGig($gig, ['hall' => [...$hall, 'plan' => 'plans/forged.png']])->assertUnprocessable()->assertJsonValidationErrorFor('hall.plan');
        saveGig($gig, ['hall' => [...$hall, 'plan' => $token]])->assertRedirect();

        $plan = (string) Hall::query()->sole()->plan;
        expect($plan)->toMatch('#^plans/[A-Za-z0-9]{40}\.png$#');
        Storage::disk('local')->assertExists($plan)->assertMissing($old);
    });

    it('shares the related records with a copy, also one that the user can\'t reach', function (bool $isTrashed) {
        $gig = gig(['promoter_id' => Band::query()->create(['name' => 'Muse'])->id]);
        Rider::query()->create(['gig_id' => $gig->id, 'contact' => 'Ada']);
        if ($isTrashed) {
            $gig->hall?->delete();
        }
        from('/festival/gigs')->post("/festival/gigs/{$gig->id}/actions/replicate")->assertRedirect();

        $copy = Gig::query()->latest('id')->firstOrFail();
        expect($copy->only('title', 'hall_id', 'promoter_id'))->toBe($gig->only('title', 'hall_id', 'promoter_id'))
            ->and(Gig::query()->count())->toBe(2)->and(Rider::query()->count())->toBe(1);
    })->with([false, true]);
});

describe('the policy of the related record', function () {
    it('shows its values alone to a user who may not change it', function () {
        actingAs(user('proofreader', 'joan@example.com'));
        $gig = gig();
        $page = gigPage($gig);
        expect(array_unique((array) data_get($page, 'resource.form.components.1.children.*.readOnly'), SORT_REGULAR))->toBe([true])->and(data_get($page, 'record.hall.name'))->toBe('Roundhouse');

        saveGig($gig, ['title' => 'Changed', 'hall' => ['id' => $gig->hall_id, 'name' => 'Mine', 'email' => 'mine@halls.test']])->assertRedirect();
        expect($gig->refresh()->title)->toBe('Changed')->and($gig->hall?->name)->toBe('Roundhouse');
        post("/festival/uploads?resource=gigs&field=hall.plan&record={$gig->id}", ['file' => sent(png(), 'plan.png')], ['Accept' => 'application/json'])->assertForbidden();
        postJson('/festival/gigs/form-state', ['field' => 'hall.name', 'action' => 'update', 'record' => (string) $gig->id, 'state' => ['hall' => ['name' => 'X']]])->assertNotFound();
    });

    it('hides it from a user who may not view it', function () {
        actingAs(user('stringer', 'joan@example.com'));
        $gig = gig();
        $page = gigPage($gig);
        expect(layoutsOf($gig))->toBe(['promoter', 'rider'])->and($page['record'])->not->toHaveKey('hall')->and((string) json_encode($page))->not->toContain('Roundhouse');

        saveGig($gig, ['title' => 'Changed', 'hall' => ['name' => 'Mine', 'email' => 'mine@halls.test']])->assertRedirect();
        expect(Hall::query()->pluck('name')->all())->toBe(['Roundhouse'])->and($gig->refresh()->title)->toBe('Changed');
    });

    it('decides on each field by the related record', function () {
        actingAs(user('admin', 'joan@example.com'));
        $gig = gig(['hall_id' => hall(['door_code' => 'door-90417355'])->id]);
        // The model hides the code, so the page shows its field without it.
        expect(data_get(gigPage($gig), 'resource.form.components.1.children.*.name'))->toBe(['name', 'email', 'door_code', 'band_id', 'plan'])
            ->and((string) json_encode(gigPage($gig)))->not->toContain('door-90417355');
        Event::fake([RecordUpdated::class]);
        saveGig($gig, ['hall' => ['id' => $gig->hall_id, 'name' => 'Roundhouse', 'email' => 'desk@roundhouse.test', 'door_code' => 'door-73550419']])->assertRedirect();

        expect($gig->refresh()->hall?->door_code)->toBe('door-73550419');
        Event::assertDispatched(RecordUpdated::class, fn (RecordUpdated $event): bool => ! str_contains((string) json_encode($event->changes), 'door-73550419'));
    });

    it('keeps one that its resource locks as it is', function () {
        $gig = gig();
        Rider::query()->create(['gig_id' => $gig->id, 'contact' => 'Ada', 'signed' => true]);
        expect(array_unique((array) data_get(gigPage($gig), 'resource.form.components.3.children.*.readOnly'), SORT_REGULAR))->toBe([true]);
        saveGig($gig, ['rider' => ['id' => 1, 'contact' => 'Mine']])->assertRedirect();

        expect(Rider::query()->sole()->contact)->toBe('Ada');
    });

    it('puts no other in the place of one that the panel shows nobody', function (Closure $hide) {
        $gig = gig(['promoter_id' => Band::query()->create(['name' => 'Muse'])->id]);
        $hide($gig);
        expect(layoutsOf($gig))->toHaveCount(2);
        saveGig($gig, ['promoter' => ['name' => 'Mine'], 'hall' => ['name' => 'Mine', 'email' => 'mine@halls.test']]);

        expect($gig->refresh()->only('hall_id', 'promoter_id'))->toBe(['hall_id' => 1, 'promoter_id' => 1])->and(DB::table('halls')->count() + DB::table('bands')->count())->toBe(2);
    })->with([
        'in the trash' => [fn (Gig $gig) => $gig->hall?->delete()],
        'outside the resource\'s query' => [fn (Gig $gig) => $gig->promoter?->update(['secret' => true])],
    ]);
});
