<?php

declare(strict_types=1);

namespace Halogen\Http;

use Halogen\PanelDefinition;
use Halogen\Schema\Absent;
use Halogen\Schema\Auth;
use Halogen\Schema\Density;
use Halogen\Schema\Panel;
use Halogen\Schema\SharedProps;
use Halogen\Schema\Sidebar;
use Illuminate\Http\Request;

/**
 * The props of every page.
 *
 * @internal
 */
final readonly class SharedPanel
{
    public function __construct(private PanelDefinition $panel) {}

    /** @return array<string, mixed> */
    public function props(Request $request): array
    {
        $catalog = Catalog::current();
        $props = new SharedProps(
            auth: new Auth(user: null),
            panel: new Panel(
                brandName: $this->panel->brandName ?? config()->string('app.name'),
                catalogUrl: self::catalogUrl($this->panel, $catalog),
                density: Density::Comfortable,
                formattingLocale: $catalog->locale,
                locale: $catalog->locale,
                loginField: 'email',
                path: rtrim("/{$this->panel->path}", '/'),
                sidebar: new Sidebar(isCollapsed: $request->cookie('sidebar_state') === 'false' ? true : Absent::Property),
                timezone: config()->string('app.timezone'),
            ),
        );

        /** @var array<string, mixed> */
        return (array) $props->jsonSerialize();
    }

    public static function catalogUrl(PanelDefinition $panel, Catalog $catalog): string
    {
        return route("halogen.{$panel->id}.lang", ['locale' => $catalog->locale, 'id' => StaticFile::hash($catalog->module())], absolute: false);
    }
}
