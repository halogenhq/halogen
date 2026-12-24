<?php

declare(strict_types=1);

namespace Database\Seeders;

// #region getting-started/tutorial/set-up-9
use App\Enums\Role;
use App\Models\User;
use Illuminate\Database\Seeder;

/** Both log in with the password `password`. */
final class TeamSeeder extends Seeder
{
    public function run(): void
    {
        foreach ([
            ['Olivia Martin', 'admin@example.com', Role::Admin],
            ['Sam Rivera', 'staff@example.com', Role::Staff],
        ] as [$name, $email, $role]) {
            User::query()->create(['name' => $name, 'email' => $email, 'email_verified_at' => now(), 'password' => 'password', 'role' => $role]);
        }
    }
}
// #endregion getting-started/tutorial/set-up-9
