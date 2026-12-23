<?php

use Illuminate\Database\Migrations\Migration;
use Illuminate\Database\Query\Expression;
use Illuminate\Database\Schema\Blueprint;
use Illuminate\Support\Facades\Schema;

return new class extends Migration
{
    public function up(): void
    {
        Schema::create('members', function (Blueprint $table) {
            $table->id();
            $table->string('handle')->unique();
            $table->string('email')->default('');
            $table->string('website')->nullable();
            $table->string('password');
            $table->text('bio')->default(new Expression("('')"));
            $table->text('quote')->nullable();
            $table->integer('age')->nullable();
            $table->string('plan')->default('free');
            $table->boolean('subscribed')->default(false);
            $table->boolean('agreed')->default(false);
            $table->timestamp('joined_at')->nullable();
            $table->timestamp('renews_at')->nullable();
            $table->date('born_on')->nullable();
            $table->string('note')->nullable();
            $table->timestamps();
        });
    }

    public function down(): void
    {
        Schema::dropIfExists('members');
    }
};
