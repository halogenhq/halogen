<?php

declare(strict_types=1);

namespace Halogen\Maps\Tests;

use Closure;
use Halogen\Eloquent\Columns;
use Halogen\Maps\Coordinates;
use Halogen\Maps\Maps;
use LogicException;
use PHPUnit\Framework\Attributes\DataProvider;
use PHPUnit\Framework\TestCase;

final class DeclarationTest extends TestCase
{
    #[DataProvider('refusals')]
    public function test_a_declaration_refuses(Closure $declare, string $problem): void
    {
        $this->expectException(LogicException::class);
        $this->expectExceptionMessage($problem);
        $declare();
    }

    /** @return array<string, array{Closure(): object, string}> */
    public static function refusals(): array
    {
        $venue = new Columns(Venue::class);
        $place = fn (): Coordinates => Coordinates::make($venue->latitude, $venue->longitude);

        return [
            'tiles without a zoom' => [fn () => Maps::make()->tiles('https://a.example.com/{x}/{y}.png', '© A'), 'has no {z}'],
            'tiles over http' => [fn () => Maps::make()->tiles('http://a.example.com/{z}/{x}/{y}.png', '© A'), 'needs https and one host'],
            'tiles of several hosts' => [fn () => Maps::make()->tiles('https://{s}.example.com/{z}/{x}/{y}.png', '© A'), 'needs https and one host'],
            'tiles without a credit' => [fn () => Maps::make()->tiles('https://a.example.com/{z}/{x}/{y}.png', ' '), 'name whom the map credits'],
            'a link without a longitude' => [fn () => Maps::make()->link('https://a.example.com/{lat}'), 'needs http or https, {lat} and {lng}'],
            'a link that runs a script' => [fn () => Maps::make()->link('javascript:alert("{lat}{lng}")'), 'needs http or https'],
            'a center off the world' => [fn () => $place()->center(105.8542, 21.0285), 'is no place'],
            'a zoom past the tiles' => [fn () => $place()->zoom(20), "isn't between 0 and 19"],
        ];
    }
}
