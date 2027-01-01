<?php

use Illuminate\Database\Migrations\Migration;
use Illuminate\Database\Schema\Blueprint;
use Illuminate\Support\Facades\Schema;

return new class extends Migration
{
    public function up(): void
    {
        Schema::create('users', function (Blueprint $table): void {
            $table->id();
            $table->string('name')->index();
            $table->string('email')->unique();
            $table->timestamp('email_verified_at')->nullable()->index();
            $table->string('password');
            $table->rememberToken();
            $table->string('role');
            $table->text('bio')->nullable();
            $table->string('avatar')->nullable();
            $table->string('locale', 5)->default('en');
            // A writer reads the portal in Vietnamese, or in what they chose there.
            $table->string('portal_locale', 5)->nullable();
            $table->string('timezone')->nullable();
            $table->text('api_token')->nullable();
            $table->text('app_authentication_secret')->nullable();
            $table->unsignedBigInteger('app_authentication_last_step')->nullable();
            $table->text('app_authentication_recovery_codes')->nullable();
            $table->boolean('has_email_authentication')->default(false);
            $table->json('halogen_passkeys')->nullable();
            $table->timestamps();
        });

        Schema::create('password_reset_tokens', function (Blueprint $table): void {
            $table->string('email')->primary();
            $table->string('token');
            $table->timestamp('created_at')->nullable();
        });

        Schema::create('sessions', function (Blueprint $table): void {
            $table->string('id')->primary();
            $table->foreignId('user_id')->nullable()->index();
            $table->string('ip_address', 45)->nullable();
            $table->text('user_agent')->nullable();
            $table->longText('payload');
            $table->integer('last_activity')->index();
        });
    }
};
