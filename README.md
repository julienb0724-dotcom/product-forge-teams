# Product Forge Teams

Deploy Product Forge's 5 specialist AI agents (Jony, Maya, Kai, Elena, Dev) in Microsoft Teams.

Based on the Pennyworth agent orchestration architecture, adapted for Teams via Microsoft Graph API.

## Agents

| Agent | Name | Role | Mention |
|-------|------|------|---------|
| designer | Jony | UX/UI Design Lead | @Jony |
| pm | Maya | Product Manager | @Maya |
| architect | Kai | Technical Architect | @Kai |
| strategist | Elena | Market Strategist | @Elena |
| engineer | Dev | Software Engineer | @Dev |

## Setup

### 1. Azure App Registration

1. Go to Azure Portal > App Registrations > New Registration
2. Name: "Product Forge Bot"
3. Supported account types: Single tenant
4. Add API permission: Microsoft Graph > Application > ChannelMessage.Read.All, ChannelMessage.Send, Team.ReadBasic.All
5. Create client secret
6. Note: Tenant ID, Client ID, Client Secret

### 2. Teams Bot Channel

1. Go to Azure Portal > Bot Services > Create
2. Link to your App Registration
3. Add Teams channel
4. Install bot in your Team

### 3. Configure

```bash
cp deploy/server.env.example deploy/server.env
# Edit with your Azure credentials and team/channel IDs
```

### 4. Run

```bash
just up      # Start all containers
just logs    # Watch logs
just down    # Stop
```

## Architecture

```
Microsoft Teams
    | (Graph API polling / webhook)
Teams Adapter (Rust)
    |-- TeamsAuth (Azure AD OAuth2)
    |-- TeamsClient (Graph API)
    +-- TeamsEventListener (polling)
    | (PlatformEvent)
Event Router
    |-- @Jony -> designer agent
    |-- @Maya -> pm agent
    |-- @Kai -> architect agent
    |-- @Elena -> strategist agent
    |-- @Dev -> engineer agent
    +-- (no @mention) -> all agents
    |
Agent Runtime (Claude API)
    |
Response posted to Teams thread
```

## Usage in Teams

- **Ask everyone:** Just type in the channel
- **Ask one agent:** @mention them: "@Jony what should the home screen look like?"
- **Thread replies:** All replies in a thread maintain context
- **Approval:** React with thumbs-up to approve, reply to request changes
