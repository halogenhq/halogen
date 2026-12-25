<?php

declare(strict_types=1);

namespace Halogen\Permissions;

use Illuminate\Auth\Events\Authenticated;
use Illuminate\Support\Facades\Event;
use Spatie\Permission\Models\Role;

/** The plugin that the plugin directory's check boots, whose user is a super admin and so opens the roles. */
final class CheckPermissions
{
    public static function make(): Permissions
    {
        $plugin = Permissions::make();
        Event::listen(function (Authenticated $event) use ($plugin): void {
            if ($event->user instanceof CheckUser) {
                $role = Role::query()->firstOrCreate(['name' => $plugin->superAdmin, 'guard_name' => $event->guard]);
                $event->user->roles()->syncWithoutDetaching($role);
            }
        });

        return $plugin;
    }
}
