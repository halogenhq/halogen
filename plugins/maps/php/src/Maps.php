<?php

declare(strict_types=1);

namespace Halogen\Maps;

use Halogen\AssetModule;
use Halogen\Panel;
use Halogen\Plugin;
use Halogen\Security\Directive;
use LogicException;

/** Maps for the places of `Coordinates`, from OpenStreetMap's tiles unless `tiles()` names others. */
final class Maps implements Plugin
{
    /** @internal */
    public const string PICKER = 'MapsPicker';

    /** @internal */
    public const string ENTRY = 'MapsEntry';

    /** @internal */
    public private(set) string $tiles = 'https://tile.openstreetmap.org/{z}/{x}/{y}.png';

    /** @internal */
    public private(set) string $attribution = '&copy; <a href="https://www.openstreetmap.org/copyright">OpenStreetMap</a> contributors';

    /** @internal */
    public private(set) string $link = 'https://www.openstreetmap.org/?mlat={lat}&mlon={lng}#map=16/{lat}/{lng}';

    public static function make(): self
    {
        return new self;
    }

    /**
     * Loads the maps from another tile server, whose host the panel's content security policy then allows.
     *
     * @param  string  $url  Such as `https://tiles.example.com/{z}/{x}/{y}.png`. The browser reads it, with any key in it.
     * @param  string  $attribution  The credit that the server asks for, as HTML.
     */
    public function tiles(string $url, string $attribution): self
    {
        foreach (['{z}', '{x}', '{y}'] as $part) {
            if (! str_contains($url, $part)) {
                throw new LogicException("Maps::tiles(): the URL [{$url}] has no {$part}.");
            }
        }
        if (self::origin($url) === null) {
            throw new LogicException("Maps::tiles(): the URL [{$url}] needs https and one host, without a placeholder in it.");
        }
        if (trim($attribution) === '') {
            throw new LogicException('Maps::tiles(): name whom the map credits, as the tile server asks.');
        }
        $this->tiles = $url;
        $this->attribution = $attribution;

        return $this;
    }

    /** @param string $url Where an entry and a column open a place, such as `https://maps.example.com/?q={lat},{lng}`. */
    public function link(string $url): self
    {
        if (preg_match('~^https?://~', $url) !== 1 || ! str_contains($url, '{lat}') || ! str_contains($url, '{lng}')) {
            throw new LogicException("Maps::link(): the URL [{$url}] needs http or https, {lat} and {lng}.");
        }
        $this->link = $url;

        return $this;
    }

    public function id(): string
    {
        return 'maps';
    }

    public function schema(): int
    {
        return 1;
    }

    public function register(Panel $panel): void
    {
        $panel->assetModules([
            AssetModule::embedded('maps-panel', __DIR__.'/../dist', 'maps.js')->schema(1)
                ->components([self::PICKER, self::ENTRY])
                ->stylesheets(['leaflet.css', 'maps.css']),
        ])->contentSecurityPolicy(Directive::ImgSrc, [(string) self::origin($this->tiles)]);
    }

    private static function origin(string $url): ?string
    {
        return preg_match('~^https://[a-z0-9.-]+(:\d+)?(?=/)~i', $url, $origin) === 1 ? $origin[0] : null;
    }
}
