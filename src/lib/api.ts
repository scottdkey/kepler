import { invoke } from "@tauri-apps/api/core";

// API client for interacting with the Rust SDK
// All types are imported from generated.ts (generated from Rust/GraphQL schema)
export class UnraidClient {
  /**
   * List all configured servers
   */
  static async listServers(): Promise<string[]> {
    return invoke<string[]>("list_servers");
  }

  /**
   * Get server configuration
   */
  static async getServerConfig(serverName: string): Promise<any> {
    return invoke("get_server_config", { serverName });
  }

  /**
   * Execute a GraphQL query on an Unraid server
   * Types are inferred from the generated types
   */
  static async executeQuery<T = any>(
    serverName: string,
    queryName: string,
    variables?: Record<string, any>
  ): Promise<{ data: T }> {
    return invoke("execute_unraid_query", {
      serverName,
      queryName,
      variables: variables || {},
    });
  }

  /**
   * Execute a GraphQL mutation on an Unraid server
   * Types are inferred from the generated types
   */
  static async executeMutation<T = any>(
    serverName: string,
    mutationName: string,
    variables?: Record<string, any>
  ): Promise<{ data: T }> {
    return invoke("execute_unraid_mutation", {
      serverName,
      mutationName,
      variables: variables || {},
    });
  }

  /**
   * List all available queries for a server
   */
  static async listQueries(serverName: string): Promise<string[]> {
    return invoke<string[]>("list_unraid_queries", { serverName });
  }

  /**
   * List all available mutations for a server
   */
  static async listMutations(serverName: string): Promise<string[]> {
    return invoke<string[]>("list_unraid_mutations", { serverName });
  }

  /**
   * Introspect the GraphQL schema for a server
   */
  static async introspectSchema(serverName: string): Promise<any> {
    return invoke("introspect_unraid_schema", { serverName });
  }
}
