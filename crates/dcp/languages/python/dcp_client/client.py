"""DCP Client implementation with async/await support."""

import asyncio
import json
from typing import Any, Callable, Dict, List, Optional, Union

from .transport import Transport, TcpTransport, StdioTransport, SseTransport
from .errors import DcpError, ConnectionError, TimeoutError, ProtocolError


class DcpClient:
    """DCP client with async/await support for all MCP operations."""
    
    def __init__(self, transport: Transport, timeout: float = 30.0):
        """Initialize DCP client with a transport.
        
        Args:
            transport: The transport to use for communication
            timeout: Default timeout for requests in seconds
        """
        self.transport = transport
        self.timeout = timeout
        self._request_id = 0
        self._pending: Dict[int, asyncio.Future] = {}
        self._notification_handlers: Dict[str, Callable] = {}
        self._receive_task: Optional[asyncio.Task] = None
        self._initialized = False
        self._server_capabilities: Dict[str, Any] = {}
    
    @classmethod
    async def connect_tcp(cls, host: str, port: int, timeout: float = 30.0) -> "DcpClient":
        """Connect via TCP.
        
        Args:
            host: Server hostname
            port: Server port
            timeout: Connection timeout
            
        Returns:
            Connected DcpClient instance
        """
        transport = await TcpTransport.connect_to(host, port, timeout)
        client = cls(transport, timeout)
        client._start_receive_loop()
        return client

    @classmethod
    async def connect_stdio(cls, command: List[str], timeout: float = 30.0) -> "DcpClient":
        """Connect via stdio to a subprocess.
        
        Args:
            command: Command and arguments to spawn
            timeout: Request timeout
            
        Returns:
            Connected DcpClient instance
        """
        transport = await StdioTransport.spawn(command)
        client = cls(transport, timeout)
        client._start_receive_loop()
        return client
    
    @classmethod
    async def connect_sse(cls, url: str, timeout: float = 30.0) -> "DcpClient":
        """Connect via Server-Sent Events.
        
        Args:
            url: SSE endpoint URL
            timeout: Request timeout
            
        Returns:
            Connected DcpClient instance
        """
        transport = await SseTransport.connect_to(url, timeout)
        client = cls(transport, timeout)
        client._start_receive_loop()
        return client
    
    def _start_receive_loop(self) -> None:
        """Start the background receive loop."""
        self._receive_task = asyncio.create_task(self._receive_loop())
    
    async def _receive_loop(self) -> None:
        """Background loop to receive and dispatch messages."""
        while self.transport.is_connected:
            try:
                message = await self.transport.receive()
                if message is None:
                    break
                await self._handle_message(message)
            except Exception:
                break
    
    async def _handle_message(self, message: str) -> None:
        """Handle an incoming message."""
        try:
            data = json.loads(message)
        except json.JSONDecodeError:
            return
        
        # Check if it's a response (has id)
        if "id" in data and data["id"] is not None:
            request_id = data["id"]
            if request_id in self._pending:
                future = self._pending.pop(request_id)
                if "error" in data:
                    error = data["error"]
                    future.set_exception(DcpError(
                        error.get("message", "Unknown error"),
                        error.get("code"),
                        error.get("data")
                    ))
                else:
                    future.set_result(data.get("result", {}))
        
        # Check if it's a notification (no id)
        elif "method" in data:
            method = data["method"]
            if method in self._notification_handlers:
                handler = self._notification_handlers[method]
                params = data.get("params", {})
                try:
                    await handler(params)
                except Exception:
                    pass

    async def _request(self, method: str, params: Optional[Dict[str, Any]] = None) -> Any:
        """Send a JSON-RPC request and wait for response.
        
        Args:
            method: The method name
            params: Optional parameters
            
        Returns:
            The result from the response
        """
        self._request_id += 1
        request_id = self._request_id
        
        request = {
            "jsonrpc": "2.0",
            "id": request_id,
            "method": method,
        }
        if params is not None:
            request["params"] = params
        
        future: asyncio.Future = asyncio.get_event_loop().create_future()
        self._pending[request_id] = future
        
        try:
            await self.transport.send(json.dumps(request))
            return await asyncio.wait_for(future, timeout=self.timeout)
        except asyncio.TimeoutError:
            self._pending.pop(request_id, None)
            raise TimeoutError(f"Request {method} timed out")
    
    async def _notify(self, method: str, params: Optional[Dict[str, Any]] = None) -> None:
        """Send a JSON-RPC notification (no response expected).
        
        Args:
            method: The method name
            params: Optional parameters
        """
        notification = {
            "jsonrpc": "2.0",
            "method": method,
        }
        if params is not None:
            notification["params"] = params
        
        await self.transport.send(json.dumps(notification))
    
    def on_notification(self, method: str, handler: Callable) -> None:
        """Register a handler for notifications.
        
        Args:
            method: The notification method to handle
            handler: Async function to call with params
        """
        self._notification_handlers[method] = handler
    
    # =========================================================================
    # Lifecycle Methods
    # =========================================================================
    
    async def initialize(self) -> Dict[str, Any]:
        """Initialize connection and negotiate capabilities.
        
        Returns:
            Server capabilities and info
        """
        result = await self._request("initialize", {
            "protocolVersion": "2024-11-05",
            "capabilities": {},
            "clientInfo": {
                "name": "dcp-python",
                "version": "0.1.0"
            }
        })
        
        self._server_capabilities = result.get("capabilities", {})
        self._initialized = True
        
        # Send initialized notification
        await self._notify("notifications/initialized")
        
        return result
    
    @property
    def server_capabilities(self) -> Dict[str, Any]:
        """Get server capabilities from initialization."""
        return self._server_capabilities

    # =========================================================================
    # Tool Methods
    # =========================================================================
    
    async def list_tools(self) -> List[Dict[str, Any]]:
        """List available tools.
        
        Returns:
            List of tool definitions
        """
        result = await self._request("tools/list", {})
        return result.get("tools", [])
    
    async def call_tool(self, name: str, arguments: Optional[Dict[str, Any]] = None) -> Dict[str, Any]:
        """Call a tool by name.
        
        Args:
            name: Tool name
            arguments: Tool arguments
            
        Returns:
            Tool execution result
        """
        params = {"name": name}
        if arguments is not None:
            params["arguments"] = arguments
        return await self._request("tools/call", params)
    
    # =========================================================================
    # Resource Methods
    # =========================================================================
    
    async def list_resources(self, cursor: Optional[str] = None) -> Dict[str, Any]:
        """List available resources.
        
        Args:
            cursor: Pagination cursor
            
        Returns:
            Resources list with optional next_cursor
        """
        params = {}
        if cursor is not None:
            params["cursor"] = cursor
        return await self._request("resources/list", params)
    
    async def read_resource(self, uri: str) -> Dict[str, Any]:
        """Read a resource by URI.
        
        Args:
            uri: Resource URI
            
        Returns:
            Resource content
        """
        return await self._request("resources/read", {"uri": uri})
    
    async def subscribe_resource(self, uri: str) -> None:
        """Subscribe to resource changes.
        
        Args:
            uri: Resource URI to subscribe to
        """
        await self._request("resources/subscribe", {"uri": uri})
    
    async def unsubscribe_resource(self, uri: str) -> None:
        """Unsubscribe from resource changes.
        
        Args:
            uri: Resource URI to unsubscribe from
        """
        await self._request("resources/unsubscribe", {"uri": uri})
    
    # =========================================================================
    # Prompt Methods
    # =========================================================================
    
    async def list_prompts(self) -> List[Dict[str, Any]]:
        """List available prompts.
        
        Returns:
            List of prompt definitions
        """
        result = await self._request("prompts/list", {})
        return result.get("prompts", [])
    
    async def get_prompt(self, name: str, arguments: Optional[Dict[str, str]] = None) -> Dict[str, Any]:
        """Get a prompt with arguments.
        
        Args:
            name: Prompt name
            arguments: Prompt arguments
            
        Returns:
            Rendered prompt
        """
        params = {"name": name}
        if arguments is not None:
            params["arguments"] = arguments
        return await self._request("prompts/get", params)

    # =========================================================================
    # Logging Methods
    # =========================================================================
    
    async def set_log_level(self, level: str) -> None:
        """Set the server log level.
        
        Args:
            level: Log level (debug, info, warn, error)
        """
        await self._request("logging/setLevel", {"level": level})
    
    # =========================================================================
    # Sampling Methods
    # =========================================================================
    
    async def create_message(
        self,
        messages: List[Dict[str, Any]],
        model_preferences: Optional[Dict[str, Any]] = None,
        system_prompt: Optional[str] = None,
        max_tokens: int = 1024
    ) -> Dict[str, Any]:
        """Create a message using LLM sampling.
        
        Args:
            messages: Conversation messages
            model_preferences: Model selection preferences
            system_prompt: Optional system prompt
            max_tokens: Maximum tokens to generate
            
        Returns:
            Generated message
        """
        params = {
            "messages": messages,
            "maxTokens": max_tokens
        }
        if model_preferences is not None:
            params["modelPreferences"] = model_preferences
        if system_prompt is not None:
            params["systemPrompt"] = system_prompt
        
        return await self._request("sampling/createMessage", params)
    
    # =========================================================================
    # Completion Methods
    # =========================================================================
    
    async def complete(
        self,
        ref: Dict[str, str],
        argument: Dict[str, str]
    ) -> Dict[str, Any]:
        """Get completions for an argument.
        
        Args:
            ref: Reference (type and name)
            argument: Argument to complete
            
        Returns:
            Completion suggestions
        """
        return await self._request("completion/complete", {
            "ref": ref,
            "argument": argument
        })
    
    # =========================================================================
    # Connection Management
    # =========================================================================
    
    async def close(self) -> None:
        """Close the connection."""
        if self._receive_task:
            self._receive_task.cancel()
            try:
                await self._receive_task
            except asyncio.CancelledError:
                pass
        
        await self.transport.close()
        self._initialized = False
    
    async def reconnect(self) -> None:
        """Reconnect to the server."""
        await self.transport.close()
        await self.transport.connect()
        self._start_receive_loop()
        
        # Re-initialize if we were initialized before
        if self._initialized:
            await self.initialize()
    
    @property
    def is_connected(self) -> bool:
        """Check if client is connected."""
        return self.transport.is_connected
    
    async def __aenter__(self) -> "DcpClient":
        """Async context manager entry."""
        return self
    
    async def __aexit__(self, exc_type, exc_val, exc_tb) -> None:
        """Async context manager exit."""
        await self.close()
