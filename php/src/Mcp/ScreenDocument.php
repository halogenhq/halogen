<?php

declare(strict_types=1);

namespace Halogen\Mcp;

use Halogen\Http\Catalog;
use Halogen\I18n\Catalogs;
use Halogen\PanelDefinition;
use LogicException;

/**
 * The HTML that an AI client draws the panel's screens with: the renderer's, with the words of a locale, the colors
 * that the panel registers and nobody's data, since a client may keep it for all its users.
 *
 * @internal
 */
final readonly class ScreenDocument
{
    public const string TYPE = 'text/html;profile=mcp-app';

    private const string ROOT = 'ui://halogen/screen/';

    private const string WORDS = '<script type="application/json"></script>';

    private function __construct(private string $html, private string $colors, private Catalog $catalog, public string $build) {}

    public static function isServed(PanelDefinition $panel): bool
    {
        return ($panel->programs->mcp ?? Mcp::make())->showsScreens && is_file($panel->renderer->screenDocument ?? '');
    }

    /** The one of the caller's locale. */
    public static function current(PanelDefinition $panel): self
    {
        return self::in($panel, Catalog::current());
    }

    /** The one that an address names, in its locale. One of an earlier build is gone, so its address gives today's. */
    public static function at(PanelDefinition $panel, string $uri): ?self
    {
        if (! str_starts_with($uri, self::ROOT) || ! self::isServed($panel)) {
            return null;
        }

        return self::in($panel, app(Catalogs::class)->find($panel, basename($uri)) ?? Catalog::current());
    }

    private static function in(PanelDefinition $panel, Catalog $catalog): self
    {
        $html = (string) file_get_contents($panel->renderer->screenDocument ?? '');
        if (! str_contains($html, self::WORDS)) {
            throw new LogicException("The renderer's screen document has no place for the words.");
        }

        $colors = $panel->look->registeredCss();

        return new self($html, $colors, $catalog, hash('xxh64', $html.$colors.json_encode($catalog->messages, JSON_THROW_ON_ERROR)));
    }

    /** With the build in it, since clients keep a document by its address. */
    public function uri(): string
    {
        return self::ROOT."{$this->build}/{$this->catalog->locale}";
    }

    public function html(): string
    {
        $words = json_encode(['v' => $this->build, 'locale' => $this->catalog->locale, 'messages' => $this->catalog->messages], JSON_THROW_ON_ERROR | JSON_HEX_TAG | JSON_UNESCAPED_SLASHES | JSON_UNESCAPED_UNICODE);

        return str_replace(self::WORDS, "<script type=\"application/json\">{$words}</script>".($this->colors === '' ? '' : "<style>{$this->colors}</style>"), $this->html);
    }
}
