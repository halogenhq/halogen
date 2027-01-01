<?php

declare(strict_types=1);

// #region users-and-access/mfa/3
use Illuminate\Database\Migrations\Migration;
use Illuminate\Database\Schema\Blueprint;
use Illuminate\Support\Facades\Schema;

return new class extends Migration
{
    public function up(): void
    {
        Schema::table('users', function (Blueprint $table): void {
            $table->text('app_authentication_secret')->nullable();
            $table->unsignedBigInteger('app_authentication_last_step')->nullable();
            $table->text('app_authentication_recovery_codes')->nullable();
            $table->boolean('has_email_authentication')->default(false);
            $table->json('halogen_passkeys')->nullable();
        });
    }
};
// #endregion users-and-access/mfa/3
