<?php

declare(strict_types=1);

namespace App\Providers;

use App\ForgeRenderer;
use App\Models\Publication;
use App\Models\User;
use App\Write\DraftResource;
use App\Write\MeetupResource;
use App\Write\ProfilePage;
use App\Write\SignUp;
use Halogen\Colors;
use Halogen\I18n\ChosenLocale;
use Halogen\Mcp\Mcp;
use Halogen\Panel;
use Halogen\PanelProvider;
use Illuminate\Http\Request;
use Themes\Forge\ForgeTheme;

/** The portal where the magazine's writers pitch and draft, staff and freelance, and where a freelance writer signs up. */
final class WritePanelProvider extends PanelProvider
{
    public function panel(): Panel
    {
        $renderer = ForgeRenderer::chosen();

        return Panel::make('write')
            ->renderer($renderer->renderer())
            ->accessFor('view-portal')
            ->favicon('/favicon.ico')
            // A staff writer works in both panels, and tells the portal by its blue.
            ->colors(Colors::make()->primary('#1447e6'))
            // Writers log in on the magazine's own page.
            ->withoutLogin()
            ->registration(SignUp::class)
            ->emailVerification()
            ->profile(ProfilePage::class)
            ->accountDeletionFor('delete-own-portal-account')
            ->onAccountDeletion(fn (User $user) => $user->handOverPosts())
            ->tenant(Publication::class)
            ->userAvatarUsing(fn (User $user): ?string => $user->avatarUrl())
            // The portal has no dashboard: a writer comes to write.
            ->homeUrlUsing(fn (): string => DraftResource::indexUrl())
            ->locale('vi')
            ->locales(['vi', 'en'])
            // A writer's own choice, apart from the staff panel's language.
            ->localeUsing(fn (Request $request): ?string => $request->user()->portal_locale ?? ChosenLocale::of($request))
            ->onLocaleChanged(function (User $user, string $locale): void {
                $user->forceFill(['portal_locale' => $locale])->save();
            })
            ->topNavigation()
            // Browsers keep no copy of a logged-in user's pages.
            ->authMiddleware(['cache.headers:private;no_store'])
            ->timezone('Asia/Ho_Chi_Minh')
            ->translations('en', base_path('../../../examples/forge/lang/overrides/en.json'))
            ->translations('vi', base_path('../../../examples/forge/lang/overrides/vi.json'))
            ->resources([DraftResource::class, MeetupResource::class])
            ->accessTokens()
            ->mcp(Mcp::make())
            ->theme($renderer->theme())
            ->themePreset(ForgeTheme::make());
    }
}
