<?php

namespace Database\Factories;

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
            'name' => 'Sam Rivera',
            'email' => Str::random(8).'@example.com',
            'password' => 'password',
            'role' => Role::Staff,
        ];
    }
}
