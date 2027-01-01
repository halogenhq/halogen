<?php

declare(strict_types=1);

namespace Halogen\Translatable\Tests;

use Halogen\I18n\Translation;
use Halogen\Translatable\TranslatableDriver;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Foundation\Auth\User;
use Illuminate\Support\Facades\Event;
use InvalidArgumentException;
use Spatie\Translatable\Events\TranslationHasBeenSetEvent;
use Spatie\Translatable\Facades\Translatable;
use Spatie\Translatable\HasTranslations;

final class TranslatableTest extends TestCase
{
    protected function setUp(): void
    {
        parent::setUp();
        $this->actingAs((new User)->forceFill(['id' => 1]));
    }

    public function test_the_panel_boots(): void
    {
        $this->assertPanelBoots();
    }

    public function test_it_translates_the_columns_that_the_model_names(): void
    {
        $this->assertTrue($this->driver()->isTranslatable(new Meetup, 'title'));
        $this->assertFalse($this->driver()->isTranslatable(new Meetup, 'city'));
        $this->assertFalse($this->driver()->isTranslatable(new Talk, 'title'));
        $this->assertThrows(fn () => $this->driver()->getTranslation(new Talk, 'title', 'en', false), InvalidArgumentException::class, 'use '.HasTranslations::class);
    }

    public function test_a_create_sets_each_locale_through_the_mutator_and_spaties_event(): void
    {
        $set = $this->setLocales();
        $created = null;
        Meetup::created(function (Meetup $meetup) use (&$created): void {
            $created = $meetup->getTranslations('title');
        });

        $this->post('/admin/meetups', ['title' => ['en' => 'PHP  meetup', 'vi' => 'Gặp mặt  PHP'], 'city' => 'Hanoi'])->assertSessionHasNoErrors();

        $stored = ['en' => 'PHP meetup', 'vi' => 'Gặp mặt PHP'];
        $this->assertSame($stored, $this->titles());
        $this->assertSame($stored, $created);
        $this->assertSame(['en', 'vi'], $set->getArrayCopy());
    }

    public function test_an_edit_sets_the_changed_locales_alone_and_keeps_one_that_the_panel_doesnt_list(): void
    {
        $meetup = $this->meetup(['en' => 'PHP meetup', 'vi' => 'Gặp mặt PHP', 'fr' => 'Rencontre PHP'], 'Hanoi');
        $set = $this->setLocales();

        $this->patch("/admin/meetups/{$meetup->id}", ['title' => ['en' => 'PHP night', 'vi' => 'Gặp mặt PHP'], 'city' => 'Hanoi'], ['If-Match' => '*'])->assertSessionHasNoErrors();
        $this->assertSame(['en'], $set->getArrayCopy());
        $this->patch("/admin/meetups/{$meetup->id}", ['title' => ['en' => 'PHP night', 'vi' => ' '], 'city' => 'Hanoi'], ['If-Match' => '*'])->assertSessionHasNoErrors();

        $this->assertEquals(['en' => 'PHP night', 'fr' => 'Rencontre PHP'], $this->titles());
    }

    public function test_the_list_and_the_view_page_read_as_the_model_does_and_name_the_locale_that_gave_the_text(): void
    {
        $meetup = $this->meetup(['vi' => 'Gặp mặt PHP'], 'Hanoi');

        $this->panel()->get('meetups?locale=en')
            ->assertProp('records.data.0.title', 'Gặp mặt PHP (Hanoi)')
            ->assertProp('records.data.0.$locales', ['title' => 'vi']);
        $this->panel()->get("meetups/{$meetup->id}?locale=en")->assertProp('record.title', 'Gặp mặt PHP (Hanoi)');
    }

    public function test_the_edit_form_shows_what_the_column_stores(): void
    {
        $meetup = $this->meetup(['en' => 'PHP meetup'], 'Berlin');

        $this->panel()->get("meetups/{$meetup->id}/edit")->assertProp('record.title', ['en' => 'PHP meetup']);
    }

    public function test_a_list_searches_and_filters_the_locale_that_it_shows(): void
    {
        $this->meetup(['en' => 'Morning', 'vi' => 'Buổi sáng'], 'Berlin');
        $this->meetup(['en' => 'Evening'], 'Berlin');

        $titles = fn (string $query): array => array_column($this->panel()->get("meetups?{$query}")->prop('records.data'), 'title');
        $this->assertSame(['Buổi sáng (Berlin)'], $titles('locale=vi&search='.urlencode('Buổi')));
        $this->assertSame(['Evening (Berlin)'], $titles('locale=vi&filter[title]=vi'));
    }

    public function test_it_falls_back_in_spaties_order(): void
    {
        $meetup = $this->meetup(['fr' => 'Rencontre', 'vi' => 'Gặp mặt'], 'Berlin');
        $read = fn (Meetup $meetup, bool $fallback = true): ?Translation => $this->driver()->getTranslation($meetup, 'title', 'de', $fallback);

        $this->assertNull($read($meetup));
        $this->assertSame('en', $this->driver()->fallbackLocale());
        Translatable::fallback(fallbackLocale: 'vi');
        $this->assertEquals(new Translation('Gặp mặt (Berlin)', 'vi'), $read($meetup));
        $this->assertSame('vi', $this->driver()->fallbackLocale());
        $this->assertNull($read($meetup, false));
        Translatable::fallback(fallbackAny: true);
        $this->assertEquals(new Translation('Rencontre (Berlin)', 'fr'), $read($meetup));
        $meetup->city = 'Hanoi';
        $this->assertEquals(new Translation('Gặp mặt (Hanoi)', 'vi'), $read($meetup));

        $strict = new class extends Model
        {
            use HasTranslations;

            /** @var list<string> */
            public array $translatable = ['title'];

            protected bool $useFallbackLocale = false;
        };
        $strict->setTranslation('title', 'fr', 'Rencontre');
        $this->assertNull($this->driver()->getTranslation($strict, 'title', 'de', true));
        $this->assertEquals(new Translation('Rencontre', 'fr'), $this->driver()->getTranslation($strict, 'title', 'fr', true));
    }

    public function test_a_locale_without_a_value_has_none(): void
    {
        $meetup = $this->meetup(['en' => 'PHP meetup'], 'Berlin');

        $this->assertNull($this->driver()->getTranslation($meetup, 'notes', 'en', true));
        $this->driver()->forgetTranslation($meetup, 'title', 'en');
        $this->assertNull($this->driver()->getTranslation($meetup, 'title', 'en', true));
        $this->assertSame([], $meetup->getTranslations('title'));
    }

    private function driver(): TranslatableDriver
    {
        return app(TranslatableDriver::class);
    }

    /** @param array<string, string> $title */
    private function meetup(array $title, string $city): Meetup
    {
        return Meetup::query()->create(['title' => $title, 'city' => $city]);
    }

    /** @return array<string, string> */
    private function titles(): array
    {
        return Meetup::query()->sole()->getTranslations('title');
    }

    /** @return \ArrayObject<int, string> The locales that laravel-translatable set, as its event says. */
    private function setLocales(): \ArrayObject
    {
        /** @var \ArrayObject<int, string> $locales */
        $locales = new \ArrayObject;
        Event::listen(fn (TranslationHasBeenSetEvent $event) => $locales->append($event->locale));

        return $locales;
    }
}
