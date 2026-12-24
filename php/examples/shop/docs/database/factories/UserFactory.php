<?php

namespace Database\Factories;

// #region getting-started/tutorial/set-up-4
use App\Enums\Role;
use App\Models\User;
use Illuminate\Database\Eloquent\Factories\Factory;
use Illuminate\Support\Str;

/** @extends Factory<User> */
class UserFactory extends Factory
{
    public function definition(): array
    {
        return [
            'name' => 'Olivia Martin',
            'email' => Str::lower(Str::random(8)).'@example.com',
            'email_verified_at' => now(),
            'password' => 'password',
            'role' => Role::Admin,
        ];
    }

    public function staff(): static
    {
        return $this->state(['name' => 'Sam Rivera', 'role' => Role::Staff]);
    }
}
// #endregion getting-started/tutorial/set-up-4
