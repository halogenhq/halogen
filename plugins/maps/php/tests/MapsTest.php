<?php

declare(strict_types=1);

namespace Halogen\Maps\Tests;

use Halogen\Schema\Status;
use Halogen\Testing\ResourceTester;
use PHPUnit\Framework\AssertionFailedError;

final class MapsTest extends TestCase
{
    public function test_the_panels_boot_and_serve_the_element(): void
    {
        $this->assertPanelBoots('admin');
        $this->assertPanelBoots('own');
        $this->actingAs(Member::named('Ada'));
        foreach (['maps.js', 'maps.css', 'leaflet.css', 'maps-picker.js', 'maps-entry.js', 'place-map.js'] as $file) {
            $this->get("/vendor/maps-panel/{$file}")->assertOk();
        }
    }

    public function test_a_panel_refuses_to_boot_with_a_place_in_a_column_of_text(): void
    {
        app()->register(TextPlacePanelProvider::class);

        $this->expectException(AssertionFailedError::class);
        $this->expectExceptionMessage('[name] is text');
        $this->assertPanelBoots('text');
    }

    public function test_the_elements_get_the_props_that_they_read(): void
    {
        $this->actingAs(Member::named('Ada'));
        $schemas = __DIR__.'/../resources/js/halogen';
        $venue = $this->venue('Loft', 21.0245, 105.8532);

        $this->venues()->create()->assertCustomProps('MapsPicker', "{$schemas}/maps-picker.schema.json");
        $this->venues()->edit($venue)->assertCustomProps('MapsPicker', "{$schemas}/maps-picker.schema.json");
        $this->venues()->show($venue)->assertCustomProps('MapsEntry', "{$schemas}/maps-entry.schema.json")
            ->assertProp('record.place', ['lat' => 21.0245, 'lng' => 105.8532]);
        $this->venues()->show($this->venue('Yard'))->assertProp('record.place', null);
    }

    public function test_a_save_writes_both_columns_and_refuses_half_a_place(): void
    {
        $this->actingAs(Member::named('Ada'));
        $venue = $this->venue('Loft', 21.0245, 105.8532);
        $gate = ['gate_latitude' => null, 'gate_longitude' => null];
        foreach ([
            'longitude' => ['latitude' => 21.0, 'longitude' => null],
            'latitude' => ['latitude' => 90.5, 'longitude' => 105.0],
        ] as $refused => $place) {
            $this->venues()->update($venue, ['name' => 'Loft', ...$place, ...$gate])->assertInvalid($refused);
        }
        $this->venues()->update($venue, ['name' => 'Loft', 'latitude' => 0, 'longitude' => -180, ...$gate])->assertNotified(Status::Success);
        $this->assertSame([0.0, -180.0], [$venue->refresh()->latitude, $venue->longitude]);
        $this->venues()->update($venue, ['name' => 'Loft', 'latitude' => null, 'longitude' => null, ...$gate])->assertNotified(Status::Success);
        $this->assertNull($venue->refresh()->latitude);
    }

    public function test_an_ability_keeps_the_place_of_those_who_lack_it(): void
    {
        $venue = $this->venue('Loft');
        $values = ['name' => 'Loft', 'latitude' => null, 'longitude' => null, 'gate_latitude' => '21.024500', 'gate_longitude' => '105.853200'];

        $this->actingAs(Member::named('Bao'));
        $this->venues()->update($venue, $values);
        $this->assertNull($venue->refresh()->gate_latitude);

        $this->actingAs(Member::named('Ada'));
        $this->venues()->update($venue, $values)->assertNotified(Status::Success);
        $this->assertSame('21.024500', $venue->refresh()->gate_latitude);
    }

    public function test_a_column_links_each_place_and_a_filter_takes_one(): void
    {
        $this->actingAs(Member::named('Ada'));
        $this->venue('Loft', 21.0245, 105.8532);
        $this->venue('Pier', 0.00001, -0.5);
        $this->venue('Yard');

        $rows = json_decode((string) json_encode($this->venues()->index()->prop('records.data')), true);
        $this->assertIsArray($rows);
        $this->assertSame(['21.0245, 105.8532', '0.00001, -0.5', null], array_column($rows, 'place'));
        $this->assertStringContainsString('https:\/\/www.openstreetmap.org\/?mlat=0.00001&mlon=-0.5#map=16\/0.00001\/-0.5', (string) json_encode($rows));

        $this->panel()->list('venues?'.http_build_query(['filter' => ['near' => ['latitude' => '21.1', 'longitude' => '105.9']]]))->assertCountTableRecords(1);
    }

    public function test_the_policy_of_the_panel_allows_the_tiles_host_alone(): void
    {
        $this->actingAs(Member::named('Ada'));
        $sources = fn (string $path): string => (string) preg_replace('/.*img-src ([^;]*).*/', '$1', (string) $this->get($path)->assertOk()->headers->get('Content-Security-Policy'));

        $this->assertStringContainsString('https://tile.openstreetmap.org', $sources('/admin/venues'));
        $this->assertStringContainsString('https://tiles.example.com:8443', $sources('/own/venues'));
        $this->assertStringNotContainsString('openstreetmap', $sources('/own/venues'));
    }

    public function test_the_words_are_in_vietnamese(): void
    {
        $words = json_decode((string) file_get_contents(__DIR__.'/../lang/vi.json'), true);
        $this->assertIsArray($words);
        preg_match_all('/__\((?|\'([^\']+)\'|"([^"]+)")\)/', (string) file_get_contents(__DIR__.'/../src/Coordinates.php'), $used);

        $this->assertEqualsCanonicalizing(array_values(array_unique($used[1])), array_keys($words));
    }

    private function venues(): ResourceTester
    {
        return $this->panel()->resource(VenueResource::class);
    }

    private function venue(string $name, ?float $latitude = null, ?float $longitude = null): Venue
    {
        return Venue::query()->create(['name' => $name, 'latitude' => $latitude, 'longitude' => $longitude]);
    }
}
