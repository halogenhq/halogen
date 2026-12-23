<?php

use Illuminate\Database\Migrations\Migration;
use Illuminate\Database\Query\Expression;
use Illuminate\Database\Schema\Blueprint;
use Illuminate\Support\Facades\Schema;

return new class extends Migration
{
    public function up(): void
    {
        Schema::create('subscribers', function (Blueprint $table): void {
            $table->id();
            $table->foreignId('publication_id')->constrained()->cascadeOnDelete();
            $table->string('email');
            $table->string('first_name');
            $table->string('last_name')->nullable();
            $table->string('status')->default('pending');
            // MySQL takes a JSON column's default as an expression alone.
            $table->json('interests')->default(new Expression("('[]')"));
            $table->string('locale', 5)->default('en');
            $table->string('source')->default('website');
            $table->timestamp('confirmed_at')->nullable();
            $table->timestamps();

            $table->unique(['publication_id', 'email']);
            $table->index(['publication_id', 'status', 'created_at']);
            $table->index(['publication_id', 'created_at']);
            $table->index(['publication_id', 'first_name']);
            $table->index(['publication_id', 'last_name']);
            $table->index(['publication_id', 'confirmed_at']);
        });
    }
};
