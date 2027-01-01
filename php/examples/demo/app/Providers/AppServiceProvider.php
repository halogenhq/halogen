<?php

declare(strict_types=1);

namespace App\Providers;

use App\Models\Meetup;
use App\Models\Post;
use App\Models\User;
use App\Policies\AdminPolicy;
use App\Policies\CategoryPolicy;
use App\Policies\PhotoPolicy;
use App\Policies\PortalPolicy;
use App\Policies\TopicPolicy;
use Illuminate\Database\Eloquent\Relations\Relation;
use Illuminate\Support\Facades\Gate;
use Illuminate\Support\ServiceProvider;
use Laravel\Pennant\Feature;
use Spatie\Health\Checks\Checks\CacheCheck;
use Spatie\Health\Checks\Checks\DatabaseCheck;
use Spatie\Health\Checks\Checks\UsedDiskSpaceCheck;
use Spatie\Health\Facades\Health;
use Spatie\MediaLibrary\MediaCollections\Models\Media;
use Spatie\Tags\Tag;

final class AppServiceProvider extends ServiceProvider
{
    public function boot(): void
    {
        Relation::enforceMorphMap(['post' => Post::class, 'meetup' => Meetup::class, 'user' => User::class]);
        Gate::define('view-panel', [AdminPolicy::class, 'viewPanel']);
        Gate::define('delete-own-account', [AdminPolicy::class, 'deleteOwnAccount']);
        Gate::define('view-portal', [PortalPolicy::class, 'viewPortal']);
        Gate::define('delete-own-portal-account', [PortalPolicy::class, 'deleteOwnAccount']);
        Gate::define('view-sections', [CategoryPolicy::class, 'viewAny']);
        Gate::define('requires-multi-factor-authentication', [AdminPolicy::class, 'requiresMultiFactorAuthentication']);
        Gate::define('view-analytics', [AdminPolicy::class, 'viewAnalytics']);
        Gate::define('view-activity', [AdminPolicy::class, 'viewActivity']);
        Gate::define('export-activity', [AdminPolicy::class, 'exportActivity']);
        Gate::define('view-style-guide', [AdminPolicy::class, 'viewStyleGuide']);
        Gate::define('view-settings', [AdminPolicy::class, 'viewSettings']);
        Gate::define('update-settings', [AdminPolicy::class, 'updateSettings']);
        Gate::define('create-publication', [AdminPolicy::class, 'managePublications']);
        Gate::define('update-publication', [AdminPolicy::class, 'managePublications']);
        Gate::define('share-screens', [AdminPolicy::class, 'shareScreens']);
        Gate::define('invite-staff', [AdminPolicy::class, 'inviteStaff']);
        Gate::define('clear-drafts', [AdminPolicy::class, 'clearDrafts']);
        foreach (['viewHealth', 'runHealthChecks', 'viewBackups', 'manageBackups', 'downloadBackups', 'manageOperations', 'viewDocuments', 'manageDocuments'] as $ability) {
            Gate::define($ability, [AdminPolicy::class, 'keepsTheHost']);
        }
        Gate::define('viewOperations', [AdminPolicy::class, 'viewOperations']);
        Gate::define('viewWebhooks', [AdminPolicy::class, 'keepsTheWebhooks']);
        Gate::define('manageWebhooks', [AdminPolicy::class, 'keepsTheWebhooks']);
        Gate::define('viewFeatureFlags', [AdminPolicy::class, 'viewFeatureFlags']);
        Gate::define('manageFeatureFlags', [AdminPolicy::class, 'manageFeatureFlags']);
        Gate::define('viewEmailTexts', [AdminPolicy::class, 'wordsEmails']);
        Gate::define('manageEmailTexts', [AdminPolicy::class, 'wordsEmails']);
        Gate::define('viewRedirects', [AdminPolicy::class, 'viewRedirects']);
        Gate::define('manageRedirects', [AdminPolicy::class, 'manageRedirects']);
        Gate::policy(Tag::class, TopicPolicy::class);
        Gate::policy(Media::class, PhotoPolicy::class);
        // Who may make a link that shows a draft to anyone: the editors, and the writers once the editor-in-chief trusts them with it.
        Feature::define('shared_previews', fn (User $user): bool => $user->role->canEdit());
        // What an issue needs to go out: the database, the cache that holds the sessions, and room for the covers.
        Health::checks([DatabaseCheck::new(), CacheCheck::new(), UsedDiskSpaceCheck::new()]);
    }
}
