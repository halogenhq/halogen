<?php

declare(strict_types=1);

namespace Halogen\Http\Controllers;

use Halogen\Http\Catalog;
use Halogen\I18n\Catalogs;
use Halogen\I18n\ChosenLocale;
use Halogen\PanelDefinition;
use Illuminate\Http\RedirectResponse;
use Illuminate\Http\Request;
use Illuminate\Support\Facades\Auth;
use Illuminate\Support\Facades\Cookie;
use Illuminate\Validation\ValidationException;

/**
 * Keeps the language that the user chose in the user menu, or a guest on the login page.
 *
 * @internal
 */
final class LocaleController
{
    public function __invoke(Request $request, PanelDefinition $panel): RedirectResponse
    {
        $asked = $request->request->get('locale');
        $locale = is_string($asked) ? Catalogs::tag($asked) : '';
        if (! in_array($locale, $panel->languages->offered, true)) {
            throw ValidationException::withMessages(['locale' => Catalog::current()->message('layout.user_menu.unknown_locale')]);
        }
        $user = Auth::user();
        if ($user !== null && $panel->languages->onChanged !== null) {
            ($panel->languages->onChanged)($user, $locale);
        }

        return redirect()->back(fallback: $panel->url())->withCookie(Cookie::forever(ChosenLocale::COOKIE, $locale, "/{$panel->path}"));
    }
}
