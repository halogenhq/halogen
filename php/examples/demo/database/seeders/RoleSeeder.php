<?php

declare(strict_types=1);

namespace Database\Seeders;

use App\Admin\PersonaRoles;
use App\Enums\Role;
use Illuminate\Database\Seeder;

/**
 * Linh Tran is the editor-in-chief, and took the activity log from the viewers' role: the board reads the magazine, not who
 * changed what in it.
 */
final class RoleSeeder extends Seeder
{
    use SeedsRecords;

    public function run(PersonaRoles $roles): void
    {
        $roles->appointEditorInChief($this->member('test@example.com'));
        $roles->of(Role::Viewer)->revokePermissionTo('Gate::view_activity');
    }
}
