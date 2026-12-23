<?php

declare(strict_types=1);

namespace App\Providers;

use App\Models\Publication;
use App\Models\User;
use App\Write\DraftResource;
use App\Write\ProfilePage;
use App\Write\SignUp;
use Halogen\Colors;
use Halogen\Mcp\Mcp;
use Halogen\Panel;
use Halogen\PanelProvider;
use Halogen\React\React;
use Themes\Forge\ForgeTheme;

/** The portal where the magazine's writers pitch and draft, staff and freelance, and where a freelance writer signs up. */
final class WritePanelProvider extends PanelProvider
{
    public function panel(): Panel
    {
        return Panel::make('write')
            ->renderer(React::class)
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
            ->locale('vi')
            ->timezone('Asia/Ho_Chi_Minh')
            ->translations('en', resource_path('messages/en.json'))
            ->translations('vi', resource_path('messages/vi.json'))
            ->resources([DraftResource::class])
            ->accessTokens()
            ->mcp(Mcp::make())
            ->theme('/build/halogen/theme.css')
            ->themePreset(ForgeTheme::make());
    }
}
