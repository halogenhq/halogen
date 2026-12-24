<?php

declare(strict_types=1);

namespace App\Providers;

use App\Models\Meetup;
use App\Models\Post;
use App\Models\User;
use App\Policies\AdminPolicy;
use App\Policies\CategoryPolicy;
use App\Policies\PortalPolicy;
use Illuminate\Database\Eloquent\Relations\Relation;
use Illuminate\Support\Facades\Gate;
use Illuminate\Support\ServiceProvider;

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
        Gate::define('view-style-guide', [AdminPolicy::class, 'viewStyleGuide']);
        Gate::define('view-settings', [AdminPolicy::class, 'viewSettings']);
        Gate::define('update-settings', [AdminPolicy::class, 'updateSettings']);
        Gate::define('create-publication', [AdminPolicy::class, 'managePublications']);
        Gate::define('update-publication', [AdminPolicy::class, 'managePublications']);
        Gate::define('reset-demo', [AdminPolicy::class, 'viewPanel']);
        Gate::define('share-screens', [AdminPolicy::class, 'shareScreens']);
        Gate::define('invite-staff', [AdminPolicy::class, 'inviteStaff']);
        Gate::define('clear-drafts', [AdminPolicy::class, 'clearDrafts']);
    }
}
