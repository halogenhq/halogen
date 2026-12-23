<?php

declare(strict_types=1);

use Illuminate\Database\Migrations\Migration;
use Illuminate\Database\Schema\Blueprint;
use Illuminate\Support\Facades\Schema;

return new class extends Migration
{
    public function up(): void
    {
        Schema::table('users', function (Blueprint $table) {
            $table->string('locale')->nullable();
            $table->string('timezone')->nullable();
        });
        Schema::create('talks', function (Blueprint $table) {
            $table->id();
            $table->string('title');
            $table->boolean('is_remote')->default(false);
            $table->string('room')->default('');
            $table->string('link')->default('');
            $table->string('review')->default('');
            $table->integer('fee')->default(0);
            $table->string('sponsor')->default('');
            $table->string('level')->default('basic');
            $table->integer('capacity')->default(0);
            $table->timestamp('starts_at')->nullable();
            $table->timestamps();
        });
    }

    public function down(): void
    {
        Schema::drop('talks');
        Schema::table('users', fn (Blueprint $table) => $table->dropColumn(['locale', 'timezone']));
    }
};
