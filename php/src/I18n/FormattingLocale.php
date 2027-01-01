<?php

declare(strict_types=1);

namespace Halogen\I18n;

use Halogen\Http\Catalog;
use Halogen\PanelDefinition;

/** The language whose way of writing numbers, amounts and dates the panel follows, such as `es-ES`. */
final class FormattingLocale
{
    /** The user's own, the panel's or that of the page. */
    public static function current(): string
    {
        $settings = app()->bound(PanelDefinition::class) ? app(PanelDefinition::class)->languages : null;
        $own = Catalogs::tag(($settings?->formattingUsing === null ? null : ($settings->formattingUsing)(request())) ?? '');

        return self::isTag($own) ? $own : $settings->formatting ?? Catalog::current()->locale;
    }

    /** @internal Whether a browser reads it as a BCP 47 tag of a language, with its script, its region and variants. */
    public static function isTag(string $locale): bool
    {
        return preg_match('/^[a-z]{2,3}(-[a-z]{4})?(-([a-z]{2}|\d{3}))?(-([a-z0-9]{5,8}|\d[a-z0-9]{3}))*$/iD', $locale) === 1;
    }
}
