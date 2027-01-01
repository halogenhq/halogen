<?php

declare(strict_types=1);

namespace Halogen\Signature\Tests;

use Halogen\Ai\AccessTokens;
use Halogen\Ai\Grant;
use Halogen\Authorization\PanelAbilities;
use Halogen\Authorization\PanelAbility;
use Halogen\Schema\AiScope;
use Halogen\Schema\Status;
use Halogen\Signature\Signed;
use Halogen\Signature\SigningMethod;
use Halogen\Testing\ResourceTester;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Http\UploadedFile;
use Illuminate\Support\Facades\DB;
use Illuminate\Support\Facades\Schema;
use Illuminate\Support\Facades\Storage;
use Illuminate\Support\Str;
use Inertia\Testing\AssertableInertia;
use PHPUnit\Framework\Attributes\DataProvider;

final class SignatureTest extends TestCase
{
    private const string PAD = __DIR__.'/../resources/js/halogen/signature-pad.schema.json';

    private const string ENTRY = __DIR__.'/../resources/js/halogen/signature-entry.schema.json';

    protected function setUp(): void
    {
        parent::setUp();
        $this->actingAs(Member::named('Ada'));
    }

    private function deliveries(): ResourceTester
    {
        return $this->panel('admin')->resource(DeliveryResource::class);
    }

    private function signed(string $title = 'Hanoi round', string $signer = 'Nguyễn Thị Ánh'): Delivery
    {
        $this->deliveries()->store(['title' => $title, 'receipt' => $this->signature($signer)])->assertValid();

        return Delivery::query()->latest('id')->firstOrFail();
    }

    public function test_the_field_signs_a_record(): void
    {
        $this->freezeSecond();
        $this->deliveries()->create()->assertCustomProps('SignaturePad', self::PAD);
        $delivery = $this->signed(signer: '  Nguyễn Thị Ánh ');

        $signed = Receipt::signature()->find($delivery);
        $this->assertSame('Nguyễn Thị Ánh', $signed?->signer);
        $this->assertSame(SigningMethod::Drawn, $signed->method);
        $this->assertSame('I received the parcels in good order.', $signed->statement);
        $this->assertSame((string) Member::named('Ada')->id, $signed->collected_by);
        $this->assertSame(now()->toIso8601ZuluString(), $signed->signed_at->toIso8601ZuluString());
        $this->assertTrue($signed->record()->first()?->is($delivery));
        $this->assertStringStartsWith("\x89PNG", $signed->picture());
        // The upload is gone, and the signature's own file stays.
        $this->assertSame([$signed->path], Storage::disk('local')->allFiles());

        $value = $this->deliveries()->edit($delivery)->assertCustomProps('SignaturePad', self::PAD)->prop('record.receipt');
        $this->assertSame(['id', 'signer', 'method', 'statement', 'signedAt', 'url', 'clearable'], array_keys($value));
        $this->assertTrue($value['clearable']);
        $changes = (string) DB::table('halogen_activity_log')->latest('id')->value('changes');
        $this->assertStringContainsString('Nguyễn Thị Ánh', (string) json_encode(json_decode($changes), JSON_UNESCAPED_UNICODE));
        $this->assertStringNotContainsString($signed->path, $changes);
    }

    public function test_an_unsigned_record_saves_and_signs_later(): void
    {
        $this->deliveries()->store(['title' => 'Hanoi round', 'receipt' => null])->assertValid();
        $delivery = Delivery::query()->sole();
        $this->assertFalse(Receipt::signature()->isSigned($delivery));
        $this->deliveries()->edit($delivery)->assertCustomProps('SignaturePad', self::PAD);

        $this->deliveries()->update($delivery, ['title' => $delivery->title, 'receipt' => $this->signature('Mai', method: 'typed')])->assertValid();
        $this->assertSame(SigningMethod::Typed, Receipt::signature()->find($delivery)?->method);
    }

    public function test_a_signature_that_nobody_accepted_is_refused(): void
    {
        $accept = 'Accept the signature first, or clear the name and the box.';
        $refuse = fn (array $receipt, string $why) => $this->deliveries()->store(['title' => 'Hanoi round', 'receipt' => $receipt])->assertInvalid(['receipt' => $why]);

        $refuse(['signer' => 'Mai'], $accept);
        $refuse(['signer' => ''], $accept);
        $refuse(['signer' => 'Mai', 'method' => 'drawn', 'upload' => ''], $accept);
        $refuse([...$this->signature('Mai'), 'method' => 'stamped'], $accept);
        $refuse($this->signature(' '), 'Type the signer\'s name, in at most 255 characters.');
        $refuse($this->signature(str_repeat('a', 256)), 'Type the signer\'s name, in at most 255 characters.');
        $refuse([...$this->signature('Mai'), 'upload' => 'a-token'], 'The signature\'s upload is gone. Sign again.');
        $refuse(['id' => 1, 'signer' => 'Mai'], 'The signature isn\'t the one that the record holds.');
        $this->assertSame(0, Delivery::query()->count());
        $this->assertSame([], $this->pictures());
    }

    public function test_the_field_takes_a_small_png_alone(): void
    {
        $send = fn (UploadedFile $file) => $this->post('/admin/uploads?resource=deliveries&field=receipt', ['file' => $file], ['Accept' => 'application/json']);
        $send(UploadedFile::fake()->image('signature.jpg'))->assertUnprocessable();
        $send(UploadedFile::fake()->image('signature.png')->size(513))->assertUnprocessable();
        $this->actingAs(Member::named('Bao'));
        $send(UploadedFile::fake()->image('signature.png'))->assertForbidden();
    }

    public function test_nobody_changes_a_signature(): void
    {
        $delivery = $this->signed();
        $held = $this->deliveries()->edit($delivery)->prop('record.receipt');
        $this->actingAs(Member::named('Dan'));
        $this->assertFalse($this->deliveries()->edit($delivery)->prop('record.receipt.clearable'));
        $update = fn (?array $receipt) => $this->deliveries()->update($delivery, ['title' => 'Hanoi evening', 'receipt' => $receipt]);

        $update($this->signature('Somebody else'))->assertInvalid(['receipt' => 'The record is already signed.']);
        $update([...$held, 'signer' => 'Somebody else'])->assertInvalid(['receipt' => 'The record is already signed.']);
        $update(null)->assertInvalid(['receipt' => 'You may not clear this signature.']);
        $this->assertSame('Hanoi round', $delivery->refresh()->title);

        $update($held)->assertValid();
        $this->assertSame('Hanoi evening', $delivery->refresh()->title);
        $this->assertSame('Nguyễn Thị Ánh', Receipt::signature()->find($delivery)?->signer);
        $this->assertCount(1, $this->pictures());
    }

    public function test_a_role_can_hold_the_ability_to_clear(): void
    {
        $this->get('/admin/deliveries')->assertOk();

        $ofDeliveries = array_filter(app(PanelAbilities::class)->all(), fn (PanelAbility $one): bool => $one->slug === 'deliveries');
        $this->assertContains('CarriedPolicy::clear_signature', array_map(fn (PanelAbility $one): string => $one->ability->name, $ofDeliveries));
    }

    public function test_a_role_decides_who_clears_a_signature_before_the_policy(): void
    {
        $delivery = $this->signed();
        $clear = fn () => $this->deliveries()->update($delivery, ['title' => $delivery->title, 'receipt' => null]);

        $this->actingAs(Member::named('Cleo'));
        $this->assertFalse($this->deliveries()->edit($delivery)->prop('record.receipt.clearable'));
        $clear()->assertInvalid(['receipt' => 'You may not clear this signature.']);
        $this->assertTrue(Receipt::signature()->isSigned($delivery));

        $this->actingAs(Member::named('Eve'));
        $this->assertTrue($this->deliveries()->edit($delivery)->prop('record.receipt.clearable'));
        $clear()->assertValid();
        $this->assertFalse(Receipt::signature()->isSigned($delivery));
    }

    public function test_who_has_the_ability_clears_a_signature_and_signs_again(): void
    {
        $delivery = $this->signed();
        $before = $this->pictures();
        $this->deliveries()->update($delivery, ['title' => $delivery->title, 'receipt' => null])->assertValid();
        $this->assertFalse(Receipt::signature()->isSigned($delivery));
        $this->assertSame([], $this->pictures());

        $this->deliveries()->update($delivery, ['title' => $delivery->title, 'receipt' => $this->signature('Mai')])->assertValid();
        // In one save too, where the field is required.
        $this->deliveries()->update($delivery, ['title' => $delivery->title, 'receipt' => $this->signature('Hoa')])->assertValid();
        $this->assertSame('Hoa', Receipt::signature()->find($delivery)?->signer);
        $this->assertCount(1, $this->pictures());
        $this->assertNotSame($before, $this->pictures());

        $closed = $this->signed('Closed');
        $this->deliveries()->update($closed, ['title' => 'Closed', 'receipt' => null])->assertInvalid(['receipt' => 'You may not clear this signature.']);
    }

    public function test_a_save_that_fails_leaves_no_picture_and_loses_none(): void
    {
        $this->withExceptionHandling();
        $receipt = $this->signature('Mai');
        rescue(fn () => $this->deliveries()->store(['title' => 'Doomed', 'receipt' => $receipt]), report: false);
        $this->assertSame(0, Delivery::query()->count());
        $this->assertSame([], $this->pictures());

        $delivery = $this->signed();
        $held = $this->pictures();
        rescue(fn () => $this->deliveries()->update($delivery, ['title' => 'Doomed', 'receipt' => null]), report: false);
        $this->assertSame($held, $this->pictures());
        $this->assertTrue(Receipt::signature()->isSigned($delivery));
    }

    public function test_an_action_signs_the_record(): void
    {
        $delivery = Delivery::query()->create(['title' => 'Hanoi round']);
        $this->actingAs(Member::named('Dan'));
        $target = "resource=deliveries&record={$delivery->id}&action=hand-over";
        $this->deliveries()->callAction(HandOver::class, $delivery, ['receipt' => ['signer' => 'Mai']])
            ->assertInvalid(['receipt' => 'Accept the signature first, or clear the name and the box.']);
        $this->assertSame('Hanoi round', $delivery->refresh()->title);

        $late = $this->signature('Mai', $target);
        $this->deliveries()->callAction(HandOver::class, $delivery, ['receipt' => $late, 'late' => true])->assertInvalid('late');
        $this->assertSame([], $this->pictures());
        $this->assertFalse(Receipt::signature()->isSigned($delivery));

        // The upload waits for the user to run the action again.
        $this->deliveries()->callAction(HandOver::class, $delivery, ['receipt' => $late])->assertValid()->assertNotified(Status::Success);
        $signed = Receipt::signature()->find($delivery);
        $this->assertSame(['Mai', (string) Member::named('Dan')->id], [$signed?->signer, $signed?->collected_by]);

        $this->deliveries()->callAction(HandOver::class, $delivery, ['receipt' => $this->signature('Hoa', $target)])->assertInvalid(['receipt' => 'The record is already signed.']);
        $this->assertCount(1, $this->pictures());
    }

    public function test_who_acts_as_another_collects_a_signature(): void
    {
        $this->actingAs(Member::named('Dan'));
        $this->impersonatedBy(Member::named('Ada'));
        $delivery = $this->signed(signer: 'Mai');
        $this->assertSame((string) Member::named('Ada')->id, Receipt::signature()->find($delivery)?->collected_by);
        $held = $this->deliveries()->edit($delivery)->prop('record.receipt');
        $this->assertIsArray($held);
        $this->assertSame([true, false], [isset($held['url']), $held['clearable']]);
    }

    public function test_a_deleted_records_signature_goes_with_its_picture(): void
    {
        $kept = $this->signed('Hue round');
        $delivery = $this->signed();
        $this->deliveries()->callAction('delete', $delivery)->assertValid();
        $this->assertSame([$kept->id], DB::table('halogen_signatures')->pluck('record_id')->all());
        $this->assertSame([Receipt::signature()->find($kept)?->path], $this->pictures());

        Receipt::signature()->clear($kept);
        $this->assertSame([], $this->pictures());
    }

    public function test_a_copy_is_unsigned(): void
    {
        $delivery = $this->signed();
        $this->deliveries()->callAction('replicate', $delivery)->assertValid();
        $copy = Delivery::query()->latest('id')->firstOrFail();
        $this->assertNotSame($delivery->id, $copy->id);
        $this->assertFalse(Receipt::signature()->isSigned($copy));
    }

    public function test_a_link_to_the_picture_is_signed_and_expires(): void
    {
        $delivery = $this->signed();
        $page = $this->deliveries()->edit($delivery);
        $held = $page->prop('record.receipt');
        $this->get($held['url'])->assertOk();
        $this->get(Str::before($held['url'], '?'))->assertForbidden();
        $this->travel(31)->minutes();
        $this->get($held['url'])->assertForbidden();

        // The link differs from the one that the form was opened with, and nothing else does.
        $this->deliveries()->update($delivery, ['title' => 'Hanoi evening', 'receipt' => $held], $page->prop('record.$version'))->assertValid();
        $this->assertSame('Hanoi evening', $delivery->refresh()->title);
    }

    public function test_the_view_page_the_list_and_the_filter_show_who_signed(): void
    {
        $signed = $this->signed();
        $unsigned = Delivery::query()->create(['title' => 'Hue round']);
        $this->deliveries()->show($signed)->assertCustomProps('SignatureEntry', self::ENTRY)->assertProp('record.receipt.signer', 'Nguyễn Thị Ánh');
        $this->deliveries()->show($unsigned)->assertCustomProps('SignatureEntry', self::ENTRY);

        $list = fn (string $query) => $this->panel('admin')->list("deliveries?{$query}");
        $list('filter[receipt]=true')->assertCanSeeTableRecords($signed)->assertCanNotSeeTableRecords($unsigned);
        $list('filter[receipt]=false')->assertCanSeeTableRecords($unsigned)->assertCanNotSeeTableRecords($signed);

        $lazy = [];
        config(['inertia.testing.ensure_pages_exist' => false]);
        $this->get('/admin/deliveries')->assertInertia(function (AssertableInertia $page) use (&$lazy): void {
            $page->reloadOnly('lazyStates', function (AssertableInertia $loaded) use (&$lazy): void {
                $lazy = (array) $loaded->toArray()['props']['lazyStates'];
            })->etc();
        });
        $this->assertSame('Nguyễn Thị Ánh', data_get($lazy, "{$signed->id}.receipt.0.name"));
        $this->assertStringContainsString('signature=', (string) data_get($lazy, "{$signed->id}.receipt.0.url"));
    }

    public function test_a_program_reads_a_signature_and_never_signs_or_clears_one(): void
    {
        $delivery = $this->signed();
        $unsigned = Delivery::query()->create(['title' => 'Hue round']);
        $token = app(AccessTokens::class)->create('admin', Member::named('Ada'), 'A script', Grant::make(...AiScope::cases()))->plainText;
        $mcp = $this->panel('admin')->mcp($token);
        $read = fn (Delivery $one) => $mcp->tool('get-record', ['resource' => 'deliveries', 'key' => (string) $one->id])->json('result.structuredContent');
        $update = fn (Delivery $one, array $values) => $mcp->tool('update-record', ['resource' => 'deliveries', 'key' => (string) $one->id, 'values' => $values, 'version' => $read($one)['version']]);

        $held = data_get($read($delivery), 'attributes.receipt');
        $this->assertSame(['id', 'signer', 'method', 'statement', 'signedAt'], array_keys((array) $held));
        $update($delivery, ['receipt' => null])->assertJsonPath('result.isError', true);
        $update($unsigned, ['receipt' => ['signer' => 'Mai', 'method' => 'typed', 'upload' => 'a-token']])->assertJsonPath('result.isError', true);
        $update($delivery, ['title' => 'Hanoi evening', 'receipt' => $held])->assertJsonPath('result.isError', false);
        $this->assertSame('Nguyễn Thị Ánh', Receipt::signature()->find($delivery)?->signer);
        $this->assertFalse(Receipt::signature()->isSigned($unsigned));
    }

    public function test_the_table_refuses_a_second_signature_that_passed_the_check(): void
    {
        $delivery = Delivery::query()->create(['title' => 'Hanoi round']);
        $receipt = $this->signature('Hoa');
        $isFirst = true;
        // Another request signs once this one found the delivery unsigned.
        Signed::creating(function (Signed $signed) use (&$isFirst): void {
            if ($isFirst) {
                $isFirst = false;
                Signed::query()->create([...$signed->getAttributes(), 'signer' => 'Mai', 'path' => 'signatures/another.png']);
            }
        });

        $this->deliveries()->update($delivery, ['title' => 'Hanoi evening', 'receipt' => $receipt])->assertInvalid(['receipt' => 'The record is already signed.']);
        $this->assertSame('Hanoi round', $delivery->refresh()->title);
        $this->assertSame([], $this->pictures());
    }

    /**
     * @param  class-string<\Halogen\Resource<Model>>  $resource
     * @param  class-string<Parcel|Crate>  $model
     * @param  'uuidMorphs'|'ulidMorphs'  $morphs
     */
    #[DataProvider('keys')]
    public function test_a_record_signs_whatever_its_key_is(string $resource, string $model, string $morphs): void
    {
        Schema::drop('halogen_signatures');
        Schema::create('halogen_signatures', self::table($morphs));
        $slug = Str::plural(Str::lower(class_basename($model)));
        $records = $this->panel('admin')->resource($resource);
        $records->store(['title' => 'Books', 'receipt' => $this->signature('Mai', "resource={$slug}")])->assertValid();
        $one = $model::query()->sole();
        $other = $model::query()->create(['title' => 'Lamps']);

        $this->assertSame('Mai', $records->edit($one)->prop('record.receipt.signer'));
        $this->assertSame((string) $one->id, Receipt::signature()->find($one)?->record_id);
        $this->panel('admin')->list("{$slug}?filter[receipt]=true")->assertCanSeeTableRecords($one)->assertCanNotSeeTableRecords($other);

        $one->delete();
        if ($one instanceof Parcel) {
            $this->assertTrue(Receipt::signature()->isSigned($one));
            $one->forceDelete();
        }
        $this->assertSame([], $this->pictures());
        $this->assertSame(0, DB::table('halogen_signatures')->count());
    }

    /** @return array<string, array{class-string, class-string, string}> */
    public static function keys(): array
    {
        return [
            'a UUID, in the trash and out of it' => [ParcelResource::class, Parcel::class, 'uuidMorphs'],
            'a ULID' => [CrateResource::class, Crate::class, 'ulidMorphs'],
        ];
    }

    public function test_the_field_speaks_the_panels_language(): void
    {
        app()->setLocale('vi');
        $props = $this->deliveries()->create()->prop('resource.form.components.1.props');
        $this->assertSame('Dùng tên làm chữ ký', $props['labels']['useName']);
        $this->assertSame(['vi', 'Asia/Ho_Chi_Minh'], [$props['locale'], $props['timeZone']]);
        $words = json_decode((string) file_get_contents(__DIR__.'/../lang/vi.json'), true);
        $this->assertSame([], array_diff($props['labels'], $words));
    }
}
