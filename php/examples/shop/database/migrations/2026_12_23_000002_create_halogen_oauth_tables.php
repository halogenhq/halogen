<?php

declare(strict_types=1);

use Illuminate\Database\Migrations\Migration;
use Illuminate\Database\Schema\Blueprint;
use Illuminate\Support\Facades\Schema;

return new class extends Migration
{
    public function up(): void
    {
        Schema::create('halogen_oauth_clients', function (Blueprint $table): void {
            $table->ulid('id')->primary();
            // A URL may be longer than an index takes, and a collation may read two as one.
            $table->string('client_hash', 64)->unique();
            $table->text('client_id');
            $table->string('name');
            $table->text('client_uri')->nullable();
            $table->text('logo_uri')->nullable();
            $table->text('redirect_uris');
            $table->boolean('is_registered');
            $table->timestamps();
        });
        Schema::create('halogen_oauth_consents', function (Blueprint $table): void {
            $table->ulid('id')->primary();
            $table->string('panel');
            $table->morphs('user');
            $table->foreignUlid('oauth_client_id')->constrained('halogen_oauth_clients')->cascadeOnDelete();
            $table->string('server', 16);
            $table->text('abilities');
            $table->text('tenants')->nullable();
            $table->text('issuer')->nullable();
            $table->timestamps();
            $table->unique(['panel', 'user_type', 'user_id', 'oauth_client_id', 'server'], 'halogen_oauth_consents_unique');
        });
        Schema::create('halogen_oauth_identities', function (Blueprint $table): void {
            $table->ulid('id')->primary();
            $table->string('identity_hash', 64)->unique();
            $table->morphs('user');
            $table->timestamp('created_at')->nullable();
        });
        Schema::create('halogen_oauth_codes', function (Blueprint $table): void {
            $table->ulid('id')->primary();
            $this->grant($table);
            $table->string('code_hash', 64)->unique();
            $table->text('redirect_uri');
            $table->string('code_challenge', 128);
            $table->timestamp('expires_at')->index();
            $table->timestamp('created_at')->nullable();
        });
        Schema::create('halogen_oauth_tokens', function (Blueprint $table): void {
            $table->ulid('id')->primary();
            $this->grant($table);
            $table->string('token_hash', 64)->unique();
            $table->string('refresh_hash', 64)->nullable()->unique();
            $table->string('code_hash', 64)->nullable()->index();
            $table->timestamp('expires_at')->index();
            $table->timestamp('refresh_expires_at')->nullable();
            $table->timestamp('revoked_at')->nullable()->index();
            $table->timestamp('created_at')->nullable();
        });
    }

    public function down(): void
    {
        foreach (['tokens', 'codes', 'identities', 'consents', 'clients'] as $table) {
            Schema::dropIfExists("halogen_oauth_{$table}");
        }
    }

    private function grant(Blueprint $table): void
    {
        $table->string('panel');
        $table->morphs('user');
        $table->foreignUlid('oauth_client_id')->constrained('halogen_oauth_clients')->cascadeOnDelete();
        $table->text('resource');
        $table->text('abilities');
        $table->text('tenants')->nullable();
    }
};
